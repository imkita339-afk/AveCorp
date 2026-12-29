//! Temporary guest room. Only the public prompt leaves the host.
use crate::{network, tunnel};
use qrcode::{QrCode, render::svg};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    io::{Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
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
#[derive(Deserialize, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Registration {
    name: String,
    device: String,
}

fn valid_device(device: &str) -> bool {
    device.len() == 32 && device.bytes().all(|c| c.is_ascii_hexdigit())
}

#[derive(Default)]
struct Room {
    turn: Context,
    round: String,
    sequence: u64,
    names: HashMap<String, String>,
    responses: BTreeMap<String, (u64, String)>,
    owners: HashMap<String, String>,
    inactive: HashSet<String>,
    pending: Vec<String>,
    recent: HashMap<String, Instant>,
    arrivals: Vec<Instant>,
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
        self.names = names
            .into_iter()
            .chain(self.pending.iter().cloned())
            .filter(|n| !self.inactive.contains(&n.to_lowercase()))
            .map(|n| (n.to_lowercase(), n))
            .collect();
        self.responses.retain(|n, _| self.names.contains_key(n));
        self.owners.retain(|n, _| self.names.contains_key(n));
    }
    fn join(&mut self, entry: Registration) -> Result<String, u16> {
        let name = normalize(&entry.name, 64).ok_or(422u16)?;
        let key = name.to_lowercase();
        if !valid_device(&entry.device) {
            return Err(400);
        }
        if self.inactive.contains(&key) {
            return Err(423);
        }
        if let Some(owner) = self.owners.get(&key) {
            return if owner == &entry.device {
                Ok(self.names[&key].clone())
            } else {
                Err(423)
            };
        }
        if self.owners.values().any(|d| d == &entry.device) {
            return Err(423);
        }
        if self.owners.len() >= 256 {
            return Err(409);
        }
        self.arrivals
            .retain(|at| at.elapsed() < Duration::from_secs(2));
        if self.arrivals.len() >= 128 {
            return Err(429);
        }
        self.arrivals.push(Instant::now());
        if !self.names.contains_key(&key) {
            self.pending.push(name.clone());
            self.names.insert(key.clone(), name);
        }
        self.owners.insert(key.clone(), entry.device);
        Ok(self.names[&key].clone())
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
            "open":self.turn.open,"ready":!self.names.is_empty()})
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
        json!({"key":self.turn.key,"rows":rows,"joined":self.owners.len()})
    }
    fn submit(&mut self, s: Submission, _ip: Ipv4Addr) -> Result<(), u16> {
        if !self.turn.open || self.round != s.round {
            return Err(409);
        }
        let key = normalize(&s.name, 64).ok_or(422u16)?.to_lowercase();
        if !self.names.contains_key(&key) {
            return Err(422);
        }
        if !valid_device(&s.device) {
            return Err(400);
        }
        let owner = self.owners.get(&key).ok_or(422u16)?;
        if owner != &s.device {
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
        if self.recent.len() >= 256 || self.recent.contains_key(&s.device) {
            return Err(429);
        }
        self.recent.insert(s.device.clone(), Instant::now());
        self.sequence += 1;
        self.responses.insert(key, (self.sequence, value));
        Ok(())
    }
}

pub struct Hands {
    pub url: String,
    pub qr: String,
    pub network: Option<network::Network>,
    _tunnel: Option<tunnel::Tunnel>,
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

impl Hands {
    pub fn start(
        requested: Option<Ipv4Addr>,
        online: bool,
        root: &std::path::Path,
        cancel: &AtomicBool,
    ) -> Result<Self, String> {
        let network = if online {
            None
        } else {
            Some(network::select(requested)?)
        };
        let ip = network
            .as_ref()
            .map(|n| n.ip)
            .unwrap_or(Ipv4Addr::LOCALHOST);
        let listener = TcpListener::bind((ip, 0))
            .map_err(|_| "Не удалось открыть страницу для гостей в этой сети.")?;
        let addr = listener
            .local_addr()
            .map_err(|_| "Не удалось определить адрес.")?;
        let tunnel = if online {
            Some(tunnel::Tunnel::open(root, addr.port(), cancel)?)
        } else {
            None
        };
        let host = tunnel
            .as_ref()
            .map(|t| t.host.clone())
            .unwrap_or_else(|| addr.to_string());
        let scheme = if online { "https" } else { "http" };
        let path = format!("/{:032x}", rand::random::<u128>());
        let url = format!("{scheme}://{host}{path}");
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
                                if let Some(ip) = if online {
                                    peer.ip().is_loopback().then_some(Ipv4Addr::LOCALHOST)
                                } else {
                                    private_ip(peer)
                                } {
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
        let h = Self {
            network,
            _tunnel: tunnel,
            url,
            qr,
            room,
            stop,
            worker: Some(worker),
        };
        if online {
            tunnel::verify(&h.url, cancel)?;
        } else {
            network::check(&h.url)?;
        }
        Ok(h)
    }
    pub fn roster(&self, game: &crate::game::Game) {
        let mut r = self.room.lock().unwrap();
        r.inactive = game
            .players
            .iter()
            .filter(|p| !p.active)
            .map(|p| p.name.to_lowercase())
            .collect();
        r.roster(
            game.players
                .iter()
                .filter(|p| p.active)
                .map(|p| p.name.clone())
                .collect(),
        );
    }
    pub fn commit_arrivals(
        &self,
        session: &mut crate::state::Session,
        root: &std::path::Path,
    ) -> Result<bool, String> {
        Self::persist(&mut self.room.lock().unwrap(), session, root)
    }
    fn persist(
        r: &mut Room,
        session: &mut crate::state::Session,
        root: &std::path::Path,
    ) -> Result<bool, String> {
        if r.pending.is_empty() {
            return Ok(false);
        }
        let mut next = session.clone();
        for name in &r.pending {
            if !next
                .game
                .players
                .iter()
                .any(|p| p.name.to_lowercase() == name.to_lowercase())
            {
                next.game.add(name)?;
            }
        }
        next.save(root)?;
        *session = next;
        r.pending.clear();
        Ok(true)
    }
    pub fn update(&self, ctx: Context) {
        self.room.lock().unwrap().update(ctx)
    }
    pub fn collect(
        &self,
        close: bool,
        session: &mut crate::state::Session,
        root: &std::path::Path,
    ) -> Result<Value, String> {
        let mut r = self.room.lock().unwrap();
        let changed = Self::persist(&mut r, session, root)?;
        let mut reply = r.host(close);
        if changed {
            reply["game"] = json!(session.game);
        }
        Ok(reply)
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
    Join(Registration),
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
        let join = method == "POST" && target == format!("{path}/join");
        if !poll && !join && target != path {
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
        if method == "GET"
            && body.is_empty()
            && headers.get("content-length").is_none_or(|v| *v == "0")
        {
            return Some(if poll { Request::State } else { Request::Page });
        }
        let scheme = if host.ends_with(".trycloudflare.com") {
            "https://"
        } else {
            "http://"
        };
        if method != "POST"
            || headers.get("origin")?.strip_prefix(scheme)? != host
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
        return if join {
            serde_json::from_slice(body).ok().map(Request::Join)
        } else {
            serde_json::from_slice(body).ok().map(Request::Submit)
        };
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
        Some(req @ (Request::Submit(_) | Request::Join(_))) => {
            let result = match req {
                Request::Join(e) => room
                    .lock()
                    .unwrap()
                    .join(e)
                    .map(|name| json!({"name":name})),
                Request::Submit(s) => room.lock().unwrap().submit(s, ip).map(|_| json!({})),
                _ => unreachable!(),
            };
            let code = match result {
                Ok(_) => "200 OK",
                Err(409) => "409 Conflict",
                Err(422) => "422 Unprocessable Content",
                Err(423) => "423 Locked",
                Err(429) => "429 Too Many Requests",
                _ => "400 Bad Request",
            };
            (
                code,
                "application/json",
                result.unwrap_or_else(|_| json!({})).to_string(),
            )
        }
        None => ("404 Not Found", "text/plain", String::new()),
    };
    stream.set_nonblocking(false)?;
    stream.set_write_timeout(Some(Duration::from_millis(1250)))?;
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
    fn guest(name: &str, id: &str) -> Registration {
        Registration {
            name: name.into(),
            device: id.repeat(32),
        }
    }

    #[test]
    fn enter_empty_room_before_first_round_and_retry() {
        let mut r = Room::default();
        assert_eq!(r.join(guest("  Саша   К. ", "a")).unwrap(), "Саша К.");
        assert_eq!(r.join(guest("саша к.", "a")).unwrap(), "Саша К.");
        assert_eq!(r.join(guest("Саша К.", "b")), Err(423));
        assert_eq!(r.join(guest("Александр", "a")), Err(423));
        assert_eq!(r.pending, ["Саша К."]);
        assert!(r.host(false)["rows"].as_array().unwrap().is_empty());
        assert_eq!(r.host(false)["joined"], 1);
        assert!(!r.public().to_string().contains("Саша"));
        r.roster(vec!["Егор".into()]);
        assert_eq!(r.names.len(), 2);
        assert_eq!(r.join(guest("егор", "b")).unwrap(), "Егор");
        assert_eq!(r.pending.len(), 1);
    }
    #[test]
    fn validate_before_joining_and_respect_host_pause() {
        let mut r = Room::default();
        r.inactive.insert("игрок".into());
        assert_eq!(r.join(guest("Игрок", "a")), Err(423));
        for invalid in ["<em>", " ", "а\nб", &"я".repeat(65)] {
            assert_eq!(r.join(guest(invalid, "a")), Err(422));
        }
        assert_eq!(r.join(guest("Иван", "x")), Err(400));
        assert!(r.pending.is_empty());
    }
    #[test]
    fn join_requires_matching_origin_in_both_modes() {
        for (scheme, host) in [
            ("http", "192.168.1.2:50000"),
            ("https", "sample.trycloudflare.com"),
        ] {
            let parse =
                |wire: &str| request(wire.as_bytes(), host, "/secret", &AtomicBool::new(false));
            let body = json!({"name":"Гость","device":"a".repeat(32)}).to_string();
            let wire = format!(
                "POST /secret/join HTTP/1.1\r\nHost: {host}\r\nOrigin: {scheme}://{host}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            assert!(matches!(parse(&wire), Some(Request::Join(_))));
            assert!(parse(&wire.replace("Origin: ", "Origin: other")).is_none());
            assert!(parse(&wire.replace("/secret/", "/invalid/")).is_none());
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
        assert_eq!(r.submit(answer(&r, "71"), ip), Err(422));
        r.join(guest("игрок", "a")).unwrap();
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
        r.join(guest("игрок", "a")).unwrap();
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
            room.join(guest("игрок", "a")).unwrap();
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
        r.join(guest("игрок", "b")).unwrap();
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
