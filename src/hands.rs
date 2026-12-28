//! Временная страница для поднятия руки. Данных игры и списка гостей здесь нет.
use qrcode::{QrCode, render::svg};
use std::{
    collections::HashMap,
    io::{Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs, UdpSocket},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

pub struct Hands {
    pub url: String,
    pub qr: String,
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
    pub fn start(raise: impl Fn(String) -> bool + Send + 'static) -> Result<Self, String> {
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
        let worker = thread::Builder::new()
            .name("hands".into())
            .spawn(move || {
                let mut recent = HashMap::new();
                while !shutdown.load(Ordering::Acquire) {
                    match listener.accept() {
                        Ok((mut stream, peer)) => {
                            if let Some(ip) = private_ip(peer) {
                                let _ = serve(
                                    &mut stream,
                                    &host,
                                    &path,
                                    ip,
                                    &mut recent,
                                    &shutdown,
                                    &raise,
                                );
                            }
                        }
                        Err(_) => thread::park_timeout(Duration::from_millis(25)),
                    }
                }
            })
            .map_err(|_| "Не удалось запустить приём заявок.")?;
        Ok(Self {
            url,
            qr,
            stop,
            worker: Some(worker),
        })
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
    Raise(String),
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
        if target != path {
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
            return Some(Request::Page);
        }
        if method != "POST"
            || headers.get("origin")?.strip_prefix("http://")? != host
            || headers.get("content-type")?.split(';').next()? != "application/json"
        {
            return None;
        }
        let len = headers.get("content-length")?.parse::<usize>().ok()?;
        if !(1..=512).contains(&len) || body.len() > len {
            return None;
        }
        if body.len() < len {
            continue;
        }
        let raw: String = serde_json::from_slice(body).ok()?;
        if raw.chars().any(|c| {
            c.is_control()
                || matches!(c, '<' | '>' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        }) {
            return None;
        }
        let name = raw.split_whitespace().collect::<Vec<_>>().join(" ");
        return (1..=64)
            .contains(&name.chars().count())
            .then_some(Request::Raise(name));
    }
}

fn allowed(recent: &mut HashMap<Ipv4Addr, Instant>, ip: Ipv4Addr) -> bool {
    recent.retain(|_, t| t.elapsed() < Duration::from_secs(3));
    if recent.len() >= 48 || recent.contains_key(&ip) {
        return false;
    }
    recent.insert(ip, Instant::now());
    true
}

fn serve(
    stream: &mut TcpStream,
    host: &str,
    path: &str,
    ip: Ipv4Addr,
    recent: &mut HashMap<Ipv4Addr, Instant>,
    stop: &AtomicBool,
    raise: &impl Fn(String) -> bool,
) -> std::io::Result<()> {
    stream.set_nonblocking(true)?;
    let req = request(&mut *stream, host, path, stop);
    if stop.load(Ordering::Acquire) {
        return Ok(());
    }
    let (status, body) = match req {
        Some(Request::Page) => ("200 OK", PAGE),
        Some(Request::Raise(name)) if allowed(recent, ip) => {
            if raise(name) {
                ("200 OK", "OK")
            } else {
                ("422 Unprocessable Content", "")
            }
        }
        Some(Request::Raise(_)) => ("429 Too Many Requests", ""),
        None => ("404 Not Found", ""),
    };
    stream.set_nonblocking(false)?;
    stream.set_write_timeout(Some(Duration::from_millis(250)))?;
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\n\
        Connection: close\r\nCache-Control: no-store\r\nReferrer-Policy: same-origin\r\n\
        X-Content-Type-Options: nosniff\r\nContent-Security-Policy: default-src 'none'; \
        style-src 'unsafe-inline'; script-src 'unsafe-inline'; connect-src 'self'; \
        frame-ancestors 'none'; base-uri 'none'; form-action 'none'\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(response.as_bytes())
}

const PAGE: &str = r##"<!doctype html>
<html lang="ru"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<meta name="theme-color" content="#110b1b"><title>Хочу ответить · AveCorp</title>
<style>
*{box-sizing:border-box}body{margin:0;background:#110b1b;color:white;font:18px/1.4 system-ui,sans-serif}
main{max-width:460px;margin:auto;padding:12vh 24px 20px}strong{color:#e2fa4b;letter-spacing:-.04em}
h1{font-size:clamp(34px,10vw,46px);line-height:1.04;letter-spacing:-.05em;margin:40px 0 24px}
label{color:#cec5db;display:block}button,input{width:100%;border-radius:16px;padding:18px;font:inherit}
input{background:#21192e;color:white;border:1px solid #695779;margin:10px 0 16px}
button{background:#e2fa4b;color:#110b1b;border:0;font-weight:750}button:disabled{opacity:.6}
input:focus-visible,button:focus-visible{outline:2px solid #e2fa4b;outline-offset:3px}p{color:#e2fa4b}
</style><main><strong>AveCorp</strong><h1>Знаете ответ?</h1>
<form><label>Ваше имя в списке ведущего<input id="guest" required maxlength="64" autocomplete="given-name" placeholder="Например, Саша К."></label>
<button>Хочу ответить</button></form><p role="status" aria-live="polite"></p></main>
<script>
const field=document.querySelector('input'),send=document.querySelector('button'),msg=document.querySelector('p');
try{field.value=localStorage.getItem('guest')||''}catch{}
document.querySelector('form').onsubmit=async e=>{
 e.preventDefault();
 const name=field.value.trim();
 if(!name){field.focus();return}
 if(send.disabled)return;
 send.disabled=true;msg.textContent='Отправляем…';
 const ctrl=new AbortController(),timer=setTimeout(()=>ctrl.abort(),6000);
 try{
  const res=await fetch(location.pathname,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(name),signal:ctrl.signal});
  if(res.ok){
   try{localStorage.setItem('guest',name)}catch{}
   msg.textContent='Рука поднята! Дождитесь, пока ведущий назовёт вас.';
  }else if(res.status===429)msg.textContent='Подождите три секунды и попробуйте ещё раз.';
  else if(res.status===422)msg.textContent='Введите имя точно как в списке. Уточните у ведущего, участвуете ли вы в раунде.';
  else msg.textContent='Проверьте имя и QR-код на экране.';
 }catch{msg.textContent='Нет связи с ведущим. Проверьте Wi-Fi и QR-код.'}
 finally{clearTimeout(timer);setTimeout(()=>send.disabled=false,3000)}
};
</script></html>"##;

#[cfg(test)]
mod tests {
    use super::*;

    fn post(host: &str, name: &str) -> String {
        let body = serde_json::to_string(name).unwrap();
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
        let body = post(host, "  Саша   К. ");
        assert_eq!(parse(&body), Some(Request::Raise("Саша К.".into())));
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
        assert_eq!(parse(&post(host, &"а".repeat(65))), None);
        assert_eq!(parse(&post(host, &"а".repeat(5000))), None);
        for name in ["  ", "<a>", "Ваня\nПетя", "К\u{202e}оля"] {
            assert_eq!(parse(&post(host, name)), None);
        }
    }

    #[test]
    fn http_roundtrip_and_throttle_on_loopback() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let addr = listener.local_addr().unwrap();
        let host = addr.to_string();
        let mut recent = HashMap::new();
        let names = std::cell::RefCell::new(Vec::new());
        let mut send = |text: &str| {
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
                &mut recent,
                &AtomicBool::new(false),
                &|name| {
                    names.borrow_mut().push(name);
                    true
                },
            )
            .unwrap();
            drop(socket);
            let mut response = String::new();
            client.read_to_string(&mut response).unwrap();
            response
        };
        let html = send(&format!("GET /secret HTTP/1.1\r\nHost: {host}\r\n\r\n"));
        assert!(html.starts_with("HTTP/1.1 200"));
        assert!(html.contains("Хочу ответить"));
        assert!(send(&post(&host, "Лена")).starts_with("HTTP/1.1 200"));
        assert!(send(&post(&host, "Олег")).starts_with("HTTP/1.1 429"));
        assert_eq!(names.into_inner(), ["Лена"]);
    }
}
