//! Discover LAN adapters without relying on the default route (often a VPN).
use serde::Serialize;
use std::{
    io::{Read, Write},
    net::{Ipv4Addr, SocketAddrV4, TcpStream},
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    NetworkManagement::{
        IpHelper::{
            FreeMibTable, GetIfEntry2, GetUnicastIpAddressTable, IF_TYPE_ETHERNET_CSMACD,
            IF_TYPE_IEEE80211, MIB_IF_ROW2, MIB_UNICASTIPADDRESS_ROW,
        },
        Ndis::IfOperStatusUp,
    },
    Networking::WinSock::{AF_INET, IpDadStatePreferred},
};

#[derive(Clone, Debug, Serialize)]
pub struct Network {
    pub ip: Ipv4Addr,
    pub label: String,
    pub kind: String,
    pub virtual_adapter: bool,
}

fn classify(ip: Ipv4Addr, kind: u32, hardware: bool, description: &str) -> (u8, &'static str) {
    let desc = description.to_ascii_lowercase();
    // The Windows mobile hotspot uses a virtual Wi-Fi interface. Prefer it when
    // sharing is active on the usual ICS address, even if Ethernet is connected.
    if desc.contains("wi-fi direct") || desc.contains("hosted network") {
        let priority = if ip == Ipv4Addr::new(192, 168, 137, 1) {
            0
        } else {
            3
        };
        return (priority, "Точка доступа");
    }
    if hardware
        && !["vpn", "tunnel", "virtual", "wireguard", "wintun"]
            .iter()
            .any(|s| desc.contains(s))
    {
        match kind {
            IF_TYPE_IEEE80211 => return (1, "Wi-Fi"),
            IF_TYPE_ETHERNET_CSMACD => return (2, "Ethernet"),
            _ => {}
        }
    }
    (4, "Виртуальная сеть")
}

fn wide(s: &[u16]) -> String {
    String::from_utf16_lossy(&s[..s.iter().position(|&w| w == 0).unwrap_or(s.len())])
}

pub fn list() -> Vec<Network> {
    let mut table = std::ptr::null_mut();
    let mut found = Vec::new();
    // SAFETY: IP Helper allocates a variable-size table of NumEntries contiguous
    // rows. Use its aligned Table offset, keep no borrowed data past FreeMibTable,
    // and access only the IPv4 union member requested with AF_INET.
    unsafe {
        if GetUnicastIpAddressTable(AF_INET, &mut table) != 0 || table.is_null() {
            return Vec::new();
        }
        let rows = std::slice::from_raw_parts(
            std::ptr::addr_of!((*table).Table).cast::<MIB_UNICASTIPADDRESS_ROW>(),
            (*table).NumEntries as usize,
        );
        for row in rows {
            let ip = Ipv4Addr::from(row.Address.Ipv4.sin_addr.S_un.S_addr.to_ne_bytes());
            if !ip.is_private() || row.DadState != IpDadStatePreferred || row.SkipAsSource != 0 {
                continue;
            }
            let mut nic: MIB_IF_ROW2 = std::mem::zeroed();
            nic.InterfaceLuid = row.InterfaceLuid;
            if GetIfEntry2(&mut nic) != 0 || nic.OperStatus != IfOperStatusUp {
                continue;
            }
            let hardware = nic.InterfaceAndOperStatusFlags._bitfield & 1 != 0;
            let (priority, kind) = classify(ip, nic.Type, hardware, &wide(&nic.Description));
            let network = Network {
                ip,
                label: wide(&nic.Alias),
                kind: kind.into(),
                virtual_adapter: priority == 4,
            };
            found.push((priority, network));
        }
        FreeMibTable(table.cast());
    }
    found.sort_by_key(|(priority, n)| (*priority, n.ip));
    let mut seen = std::collections::HashSet::new();
    found
        .into_iter()
        .map(|(_, n)| n)
        .filter(|n| seen.insert(n.ip))
        .collect()
}

fn choose(networks: Vec<Network>, requested: Option<Ipv4Addr>) -> Result<Network, String> {
    if networks.is_empty() {
        return Err(
            "Подключите компьютер к Wi-Fi, локальной сети или включите мобильный хот-спот.".into(),
        );
    }
    if let Some(ip) = requested {
        return networks
            .into_iter()
            .find(|n| n.ip == ip)
            .ok_or_else(|| "Выбранная сеть отключена. Обновите список сетей.".into());
    }
    networks
        .into_iter()
        .find(|n| !n.virtual_adapter)
        .ok_or_else(|| {
            "Доступны только виртуальные сети. Подключитесь к Wi-Fi или выберите сеть вручную."
                .into()
        })
}

pub fn select(requested: Option<Ipv4Addr>) -> Result<Network, String> {
    choose(list(), requested)
}

/// Check the exact QR endpoint directly from this PC, without DNS or a proxy.
/// A successful local request cannot prove that the router accepts other clients.
pub fn check(url: &str) -> Result<(), String> {
    const FAILED: &str =
        "Компьютер не открыл страницу гостей. Проверьте подключение или выберите другую сеть.";
    let (host, key) = url
        .strip_prefix("http://")
        .and_then(|u| u.split_once('/'))
        .ok_or(FAILED)?;
    let addr: SocketAddrV4 = host.parse().map_err(|_| FAILED)?;
    if !(addr.ip().is_private() || addr.ip().is_loopback())
        || key.is_empty()
        || !key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return Err(FAILED.into());
    }
    const LIMIT: Duration = Duration::from_millis(800);
    let deadline = Instant::now() + LIMIT;
    let mut stream = TcpStream::connect_timeout(&addr.into(), LIMIT).map_err(|_| FAILED)?;
    stream
        .set_write_timeout(Some(deadline.saturating_duration_since(Instant::now())))
        .map_err(|_| FAILED)?;
    let request = format!("GET /{key} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n");
    stream.write_all(request.as_bytes()).map_err(|_| FAILED)?;
    const PAGE: &[u8] = include_bytes!("../ui/guest.html");
    let mut response = Vec::new();
    let mut buf = [0; 4096];
    while response.len() < PAGE.len() + 8192 {
        stream
            .set_read_timeout(Some(deadline.saturating_duration_since(Instant::now())))
            .map_err(|_| FAILED)?;
        let n = stream.read(&mut buf).map_err(|_| FAILED)?;
        if n == 0 {
            break;
        }
        response.extend_from_slice(&buf[..n]);
    }
    if response.starts_with(b"HTTP/1.1 200 OK\r\n")
        && let Some(i) = response.windows(4).position(|w| w == b"\r\n\r\n")
        && &response[i + 4..] == PAGE
    {
        return Ok(());
    }
    Err(FAILED.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::BufRead, net::TcpListener};

    #[test]
    fn hotspot_and_lan_outrank_tunnels() {
        let local = Ipv4Addr::new(192, 168, 10, 4);
        let wifi = classify(local, IF_TYPE_IEEE80211, true, "Wireless").0;
        let ethernet = classify(local, IF_TYPE_ETHERNET_CSMACD, true, "Realtek").0;
        let hotspot = classify(
            Ipv4Addr::new(192, 168, 137, 1),
            IF_TYPE_IEEE80211,
            false,
            "Microsoft Wi-Fi Direct Virtual Adapter",
        )
        .0;
        assert!(hotspot < wifi && wifi < ethernet);
        for (physical, name) in [
            (false, "Example Tunnel"),
            (false, "TAP"),
            (true, "VPN Ethernet"),
        ] {
            assert!(classify(local, IF_TYPE_ETHERNET_CSMACD, physical, name).0 > ethernet);
        }
    }

    #[test]
    fn explicit_choices_must_still_exist_and_tunnels_require_consent() {
        let n = Network {
            ip: Ipv4Addr::new(172, 16, 0, 2),
            label: "VPN".into(),
            kind: "Виртуальная сеть".into(),
            virtual_adapter: true,
        };
        assert!(choose(vec![n.clone()], None).is_err());
        assert!(choose(vec![n.clone()], Some(Ipv4Addr::LOCALHOST)).is_err());
        assert_eq!(choose(vec![n.clone()], Some(n.ip)).unwrap().ip, n.ip);
        assert!(choose(vec![], None).is_err());
    }

    #[test]
    fn local_probe_verifies_host_path_status_and_guest_page() {
        for (status, page, ok) in [
            ("200 OK", include_str!("../ui/guest.html"), true),
            ("404 Not Found", "", false),
            ("200 OK", "other", false),
        ] {
            let socket = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
            let host = socket.local_addr().unwrap();
            let server = std::thread::spawn(move || {
                let (mut client, _) = socket.accept().unwrap();
                let lines: Vec<_> = std::io::BufReader::new(&client)
                    .lines()
                    .map(Result::unwrap)
                    .take_while(|line| !line.is_empty())
                    .collect();
                assert_eq!(lines[0], "GET /test HTTP/1.1");
                assert_eq!(lines[1], format!("Host: {host}"));
                write!(
                    client,
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\n\r\n{page}",
                    page.len()
                )
                .unwrap();
            });
            let result = check(&format!("http://{host}/test"));
            server.join().unwrap();
            assert_eq!(result.is_ok(), ok);
        }
    }
}
