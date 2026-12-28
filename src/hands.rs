//! Temporary, private LAN room. Only the current public prompt leaves the host.
use qrcode::{QrCode, render::svg};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashMap},
    io::{Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs, UdpSocket},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

#[derive(Deserialize, Debug, Default, Clone)]
pub struct Context {
    key: String,
    kind: String,
    prompt: String,
    open: bool,
}

#[derive(Deserialize, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Submission {
    name: String,
    round: String,
    answer: String,
    device: String,
}

#[derive(Default)]
struct Room {
    turn: Context,
    round: String,
    sequence: u64,
    names: HashMap<String, String>,
    responses: BTreeMap<String, (u64, String)>,
    owners: HashMap<String, String>,
    recent: HashMap<Ipv4Addr, Instant>,
}
fn normalize(input: &str, limit: usize) -> Option<String> {
    if input.chars().any(|c| {
        c.is_control() || matches!(c,'<'|'>'|'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
    }) {
        return None;
    }
    let cleaned = input.split_whitespace().collect::<Vec<_>>().join(" ");
    (1..=limit)
        .contains(&cleaned.chars().count())
        .then_some(cleaned)
}
impl Room {
    fn roster(&mut self, names: Vec<String>) {
        self.names = names.into_iter().map(|n| (n.to_lowercase(), n)).collect();
        self.responses.retain(|n, _| self.names.contains_key(n));
        self.owners.retain(|n, _| self.names.contains_key(n));
    }
    fn update(&mut self, context: Context) {
        if context.key != self.turn.key
            || context.kind != self.turn.kind
            || (context.kind == "hand" && context.open && !self.turn.open)
        {
            self.responses.clear();
            self.round = format!("{:032x}", rand::random::<u128>());
        }
        self.turn = context;
    }
    fn public(&self) -> Value {
        json!({"round":self.round,"kind":self.turn.kind,"prompt":self.turn.prompt,
            "open":self.turn.open&&!self.names.is_empty(),"ready":!self.names.is_empty()})
    }
    fn host(&mut self, close: bool) -> Value {
        if close {
            self.turn.open = false
        }
        let mut rows: Vec<_> = self
            .responses
            .iter()
            .filter_map(|(name, (n, text))| {
                self.names
                    .get(name)
                    .map(|name| json!({"n":n,"name":name,"text":text}))
            })
            .collect();
        rows.sort_by_key(|r| r["n"].as_u64());
        json!({"key":self.turn.key,"rows":rows})
    }
    fn submit(&mut self, s: Submission, ip: Ipv4Addr) -> Result<(), u16> {
        if !self.turn.open || self.round != s.round {
            return Err(409);
        }
        let key = normalize(&s.name, 64).ok_or(422u16)?.to_lowercase();
        if !self.names.contains_key(&key) {
            return Err(422);
        }
        if s.device.len() != 32 || !s.device.bytes().all(|c| c.is_ascii_hexdigit()) {
            return Err(400);
        }
        if self.owners.get(&key).is_some_and(|id| id != &s.device) {
            return Err(423);
        }
        let value = match self.turn.kind.as_str() {
            "price"
                if (1..=9).contains(&s.answer.len())
                    && s.answer.bytes().all(|b| b.is_ascii_digit()) =>
            {
                s.answer
            }
            "photo" => normalize(&s.answer, 120).ok_or(400u16)?,
            "taboo" => normalize(&s.answer, 32).ok_or(400u16)?,
            "hand" => String::new(),
            _ => return Err(400),
        };
        self.recent
            .retain(|_, t| t.elapsed() < Duration::from_millis(650));
        if self.recent.len() >= 256 || self.recent.contains_key(&ip) {
            return Err(429);
        }
        self.recent.insert(ip, Instant::now());
        self.owners.insert(key.clone(), s.device);
        self.sequence += 1;
        self.responses.insert(key, (self.sequence, value));
        Ok(())
    }
}

pub struct Hands {
    pub url: String,
    pub qr: String,
    room: Arc<Mutex<Room>>,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}
fn private_ip(addr: SocketAddr) -> Option<Ipv4Addr> {
    match addr {
        SocketAddr::V4(v4) if v4.ip().is_private() => Some(*v4.ip()),
        _ => None,
    }
}

fn local_ip() -> Option<Ipv4Addr> {
    // UDP connect выбирает интерфейс по таблице маршрутов, без отправки пакетов.
    let route = || {
        let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
        socket.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?;
        private_ip(socket.local_addr().ok()?)
    };
    route().or_else(|| {
        // Локальная сеть может работать без маршрута по умолчанию.
        let pc = std::env::var("COMPUTERNAME").ok()?;
        (pc.as_str(), 0)
            .to_socket_addrs()
            .ok()?
            .find_map(private_ip)
    })
}

impl Hands {
    pub fn start() -> Result<Self, String> {
        let ip = local_ip().ok_or("Подключите компьютер к частной сети Wi-Fi.")?;
        let listener = TcpListener::bind((ip, 0))
            .map_err(|_| "Не удалось открыть страницу для гостей в этой сети.")?;
        let host = listener
            .local_addr()
            .map_err(|_| "Не удалось определить адрес.")?
            .to_string();
        let path = format!("/{:032x}", rand::random::<u128>());
        let url = format!("http://{host}{path}");
        let qr = QrCode::new(url.as_bytes())
            .map_err(|_| "Не удалось создать QR-код.")?
            .render::<svg::Color>()
            .min_dimensions(220, 220)
            .build();
        let qr = qr
            .trim_start_matches(r#"<?xml version="1.0" standalone="yes"?>"#)
            .to_string();
        listener
            .set_nonblocking(true)
            .map_err(|_| "Не удалось настроить подключение.")?;
        let stop = Arc::new(AtomicBool::new(false));
        let shutdown = stop.clone();
        let room = Arc::new(Mutex::new(Room::default()));
        let server = room.clone();
        let worker = thread::Builder::new()
            .name("ave-room".into())
            .spawn(move || {
                let (tx, rx) = std::sync::mpsc::sync_channel::<(TcpStream, Ipv4Addr)>(96);
                let rx = Arc::new(Mutex::new(rx));
                thread::scope(|scope| {
                    for _ in 0..6 {
                        let rx = rx.clone();
                        let host = &host;
                        let path = &path;
                        let stop = &shutdown;
                        let room = &server;
                        scope.spawn(move || {
                            while !stop.load(Ordering::Acquire) {
                                let job = rx.lock().unwrap().recv();
                                let Ok((mut stream, ip)) = job else { break };
                                let _ = serve(&mut stream, host, path, ip, stop, room);
                            }
                        });
                    }
                    while !shutdown.load(Ordering::Acquire) {
                        match listener.accept() {
                            Ok((socket, peer)) => {
                                if let Some(ip) = private_ip(peer) {
                                    let _ = tx.try_send((socket, ip));
                                }
                            }
                            Err(_) => thread::park_timeout(Duration::from_millis(8)),
                        }
                    }
                    drop(tx);
                });
            })
            .map_err(|_| "Не удалось запустить приём ответов.")?;
        Ok(Self {
            url,
            qr,
            room,
            stop,
            worker: Some(worker),
        })
    }
    pub fn roster(&self, names: Vec<String>) {
        self.room.lock().unwrap().roster(names)
    }
    pub fn update(&self, ctx: Context) {
        self.room.lock().unwrap().update(ctx)
    }
    pub fn collect(&self, close: bool) -> Value {
        self.room.lock().unwrap().host(close)
    }
}

impl Drop for Hands {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(handle) = self.worker.take() {
            handle.thread().unpark();
            let _ = handle.join();
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Request {
    Page,
    State,
    Submit(Submission),
}

// Один запрос на соединение. Не принимаем другие пути, проксирование и chunked.
fn request(mut input: impl Read, host: &str, path: &str, stop: &AtomicBool) -> Option<Request> {
    let started = Instant::now();
    let mut buffer = [0; 8192];
    let mut size = 0;
    loop {
        // Мобильный браузер иногда заранее открывает пустое соединение.
        // Быстро освобождаем очередь, если первый байт так и не пришёл.
        let timeout = Duration::from_millis(if size == 0 { 350 } else { 1500 });
        if stop.load(Ordering::Acquire) || started.elapsed() > timeout {
            return None;
        }
        match input.read(&mut buffer[size..]) {
            Ok(0) => return None,
            Ok(n) => size += n,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                thread::park_timeout(Duration::from_millis(8));
                continue;
            }
            Err(_) => return None,
        }
        let Some(end) = buffer[..size].windows(4).position(|w| w == b"\r\n\r\n") else {
            continue;
        };
        let mut lines = std::str::from_utf8(&buffer[..end]).ok()?.split("\r\n");
        let (method, target) = lines.next()?.strip_suffix(" HTTP/1.1")?.split_once(' ')?;
        let poll = method == "GET" && target == format!("{path}/state");
        if !poll && target != path {
            return None;
        }
        let mut headers = HashMap::new();
        for line in lines {
            let (key, value) = line.split_once(':')?;
            if !key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-') {
                return None;
            }
            let key = key.to_ascii_lowercase();
            if key == "transfer-encoding" || headers.insert(key, value.trim()).is_some() {
                return None;
            }
        }
        if *headers.get("host")? != host {
            return None;
        }
        let body = &buffer[end + 4..size];
        if method == "GET" && body.is_empty() && !headers.contains_key("content-length") {
            return Some(if poll { Request::State } else { Request::Page });
        }
        if method != "POST"
            || headers.get("origin")?.strip_prefix("http://")? != host
            || headers.get("content-type")?.split(';').next()? != "application/json"
        {
            return None;
        }
        let len = headers.get("content-length")?.parse::<usize>().ok()?;
        if !(1..=1536).contains(&len) || body.len() > len {
            return None;
        }
        if body.len() < len {
            continue;
        }
        return serde_json::from_slice(body).ok().map(Request::Submit);
    }
}
const PAGE: &str = include_str!("../ui/guest.html");
fn serve(
    stream: &mut TcpStream,
    host: &str,
    path: &str,
    ip: Ipv4Addr,
    stop: &AtomicBool,
    room: &Mutex<Room>,
) -> std::io::Result<()> {
    stream.set_nonblocking(true)?;
    let req = request(&mut *stream, host, path, stop);
    if stop.load(Ordering::Acquire) {
        return Ok(());
    }
    let (status, mime, body) = match req {
        Some(Request::Page) => ("200 OK", "text/html", PAGE.to_owned()),
        Some(Request::State) => (
            "200 OK",
            "application/json",
            room.lock().unwrap().public().to_string(),
        ),
        Some(Request::Submit(s)) => {
            let code = match room.lock().unwrap().submit(s, ip) {
                Ok(()) => "200 OK",
                Err(409) => "409 Conflict",
                Err(422) => "422 Unprocessable Content",
                Err(423) => "423 Locked",
                Err(429) => "429 Too Many Requests",
                _ => "400 Bad Request",
            };
            (code, "application/json", "{}".to_owned())
        }
        None => ("404 Not Found", "text/plain", String::new()),
    };
    stream.set_nonblocking(false)?;
    stream.set_write_timeout(Some(Duration::from_millis(250)))?;
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {mime}; charset=utf-8\r\nContent-Length: {}\r\n\
        Connection: close\r\nCache-Control: no-store\r\nReferrer-Policy: same-origin\r\n\
        X-Content-Type-Options: nosniff\r\nContent-Security-Policy: default-src 'none'; \
        style-src 'unsafe-inline'; script-src 'unsafe-inline'; connect-src 'self'; \
        frame-ancestors 'none'; base-uri 'none'; form-action 'none'\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(response.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn post(host: &str, name: &str) -> String {
        let body =
            json!({"name":name,"answer":"100","round":"room","device":"b".repeat(32)}).to_string();
        format!(
            "POST /secret HTTP/1.1\r\nHost: {host}\r\nOrigin: http://{host}\r\n\
             Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        )
    }

    #[test]
    fn only_private_ipv4_is_allowed() {
        for addr in ["127.0.0.1:99", "192.0.2.1:99", "[::1]:99", "0.0.0.0:90"] {
            assert!(private_ip(addr.parse().unwrap()).is_none());
        }
        for addr in ["192.168.10.2:90", "172.20.1.3:90", "10.10.10.2:99"] {
            assert!(private_ip(addr.parse().unwrap()).is_some());
        }
    }

    #[test]
    fn page_and_raise_require_valid_path_host_and_body() {
        let host = "192.168.1.2:50000";
        let parse = |text: &str| request(text.as_bytes(), host, "/secret", &AtomicBool::new(false));
        let get = format!("GET /secret HTTP/1.1\r\nHost: {host}\r\n\r\n");
        assert_eq!(parse(&get), Some(Request::Page));
        assert_eq!(parse(&get.replace("/secret", "/")), None);
        assert_eq!(parse(&get.replace(host, "localhost")), None);
        let body = post(host, "Саша");
        assert!(matches!(parse(&body), Some(Request::Submit(_))));
        assert_eq!(
            parse(&get.replace("/secret", "/secret/state")),
            Some(Request::State)
        );
        assert_eq!(
            parse(&body.replace("Origin: http://", "Origin: http://other.")),
            None
        );
        assert_eq!(parse(&body.replace("POST", "PUT")), None);
        assert_eq!(parse(&body.replace("Host:", "Host: x\r\nHost:")), None);
        assert_eq!(
            parse(&body.replace("Host:", "Transfer-Encoding: chunked\r\nHost:")),
            None
        );
        assert_eq!(parse(&body[..body.len() - 1]), None);
        assert_eq!(parse(&post(host, &"а".repeat(5000))), None);
    }
    fn answer(s: &Room, value: &str) -> Submission {
        Submission {
            name: "  Игрок  ".into(),
            round: s.round.clone(),
            answer: value.into(),
            device: "a".repeat(32),
        }
    }
    fn context(key: &str, kind: &str) -> Context {
        Context {
            key: key.into(),
            prompt: "Подсказка".into(),
            kind: kind.into(),
            open: true,
        }
    }
    #[test]
    fn only_roster_members_can_submit_and_reopen_uses_a_fresh_key() {
        let mut r = Room::default();
        let ip = Ipv4Addr::LOCALHOST;
        r.update(context("price:0", "price"));
        assert_eq!(r.submit(answer(&r, "71"), ip), Err(422));
        r.roster(vec!["Игрок".into()]);
        assert_eq!(r.submit(answer(&r, "-41"), ip), Err(400));
        r.submit(answer(&r, "12789"), ip).unwrap();
        assert_eq!(r.submit(answer(&r, "90"), ip), Err(429));
        let mut other = answer(&r, "900");
        other.device = "b".repeat(32);
        assert_eq!(r.submit(other, ip), Err(423));
        let public = r.public().to_string();
        assert!(!public.contains("Игрок") && !public.contains("12789"));
        assert_eq!(r.host(true)["rows"][0]["text"], "12789");
        let stale = answer(&r, "0");
        assert_eq!(r.submit(answer(&r, "5"), ip), Err(409));
        r.update(context("price:1", "price"));
        assert_eq!(r.submit(stale, ip), Err(409));
        assert_eq!(r.host(false)["rows"], json!([]));
    }
    #[test]
    fn reopens_hand_queue_for_each_performance() {
        let mut r = Room::default();
        r.roster(vec!["Игрок".into()]);
        let mut c = context("mood", "hand");
        r.update(c.clone());
        r.submit(answer(&r, ""), Ipv4Addr::LOCALHOST).unwrap();
        let key = r.round.clone();
        c.open = false;
        r.update(c.clone());
        c.open = true;
        r.update(c);
        assert_ne!(key, r.round);
        assert!(r.responses.is_empty());
    }
    #[test]
    fn photo_and_taboo_answers_are_plain_text() {
        let mut room = Room::default();
        for kind in ["photo", "taboo"] {
            room.roster(vec!["игрок".into()]);
            room.update(context(kind, kind));
            room.recent.clear();
            for text in ["  ", "<b>", "x\n", "abc\u{202e}"] {
                assert_eq!(
                    room.submit(answer(&room, text), Ipv4Addr::LOCALHOST),
                    Err(400)
                );
            }
            room.submit(answer(&room, "слово"), Ipv4Addr::LOCALHOST)
                .unwrap();
            assert_eq!(room.host(false)["rows"][0]["text"], "слово");
            room.roster(vec![]);
            assert_eq!(room.host(false)["rows"], json!([]));
        }
    }
    #[test]
    fn http_roundtrip_and_throttle_on_loopback() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let addr = listener.local_addr().unwrap();
        let host = addr.to_string();
        let mut r = Room::default();
        r.roster(vec!["Игрок".into()]);
        r.update(context("1", "price"));
        r.round = "room".into();
        let room = Mutex::new(r);
        let send = |text: &str| {
            let mut client = TcpStream::connect(addr).unwrap();
            client
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            client.write_all(text.as_bytes()).unwrap();
            let (mut socket, _) = listener.accept().unwrap();
            serve(
                &mut socket,
                &host,
                "/secret",
                Ipv4Addr::LOCALHOST,
                &AtomicBool::new(false),
                &room,
            )
            .unwrap();
            drop(socket);
            let mut response = String::new();
            client.read_to_string(&mut response).unwrap();
            response
        };
        let html = send(&format!("GET /secret HTTP/1.1\r\nHost: {host}\r\n\r\n"));
        assert!(html.starts_with("HTTP/1.1 200") && html.contains("AveCorp"));
        assert!(send(&post(&host, "Игрок")).starts_with("HTTP/1.1 200"));
        assert!(send(&post(&host, "Игрок")).starts_with("HTTP/1.1 429"));
        let public = send(&format!(
            "GET /secret/state HTTP/1.1\r\nHost: {host}\r\n\r\n"
        ));
        assert!(!public.contains("Игрок") && public.contains("price"));
    }
}
