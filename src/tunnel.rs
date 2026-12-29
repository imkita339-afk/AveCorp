//! Optional internet preview. Only the ephemeral guest port is forwarded.
//! The connector is downloaded on first opt-in and pinned to one release.
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{BufRead, BufReader, Read, Write},
    os::windows::{
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
        process::CommandExt,
    },
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::System::JobObjects::*;

const SOURCE: &str = "https://github.com/cloudflare/cloudflared/releases/download/2026.12.2/cloudflared-windows-amd64.exe";
const HASH: &str = "6957105acaf646bd45a85f651057bde93738a7124dc41d6324f8abfe530a7264";
const SIZE: u64 = 56_006_800;
const DOWNLOAD: &str = "Не удалось загрузить и проверить cloudflared с GitHub. Проверьте интернет или выберите общую сеть.";
const FAILED: &str =
    "Не удалось открыть временную ссылку Cloudflare. Попробуйте ещё раз или выберите общую сеть.";
const CANCELLED: &str = "Подключение отменено.";
fn client(seconds: u64) -> ureq::Agent {
    ureq::Agent::config_builder()
        .https_only(true)
        .timeout_global(Some(Duration::from_secs(seconds)))
        .build()
        .into()
}
fn valid(path: &Path) -> bool {
    let Ok(mut file) = File::open(path) else {
        return false;
    };
    if !file.metadata().is_ok_and(|m| m.len() == SIZE) {
        return false;
    }
    let mut sha = Sha256::new();
    std::io::copy(&mut file, &mut sha).is_ok() && format!("{:x}", sha.finalize()) == HASH
}
fn connector(dir: &Path, cancel: &AtomicBool) -> Result<PathBuf, String> {
    let bin = dir.join("cloudflared-2026.12.2.exe");
    if valid(&bin) {
        return Ok(bin);
    }
    let temp = dir.join(format!("connector-{:016x}.tmp", rand::random::<u64>()));
    let mut reader = client(100)
        .get(SOURCE)
        .call()
        .map_err(|_| DOWNLOAD)?
        .into_body()
        .into_reader()
        .take(SIZE + 1);
    let mut file = File::create_new(&temp).map_err(|_| DOWNLOAD)?;
    let result = (|| {
        let mut buf = [0; 65536];
        loop {
            if cancel.load(Ordering::Acquire) {
                return Err(CANCELLED);
            }
            let n = reader.read(&mut buf).map_err(|_| DOWNLOAD)?;
            if n == 0 {
                break;
            }
            file.write_all(&buf[..n]).map_err(|_| DOWNLOAD)?;
        }
        drop(file);
        if !valid(&temp) {
            return Err(DOWNLOAD);
        }
        fs::rename(&temp, &bin).map_err(|_| DOWNLOAD)
    })();
    if let Err(e) = result {
        let _ = fs::remove_file(temp);
        return Err(e.into());
    }
    Ok(bin)
}
fn hostname(line: &str) -> Option<String> {
    let s = line
        .split_once("https://")?
        .1
        .split_whitespace()
        .next()?
        .trim_end_matches('/');
    let label = s.strip_suffix(".trycloudflare.com")?;
    (!label.is_empty()
        && label.len() <= 63
        && label
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-'))
    .then(|| s.to_owned())
}

// The connector must also stop if Windows terminates AveCorp unexpectedly.
fn attach(child: &Child) -> Result<OwnedHandle, String> {
    // SAFETY: fresh, exclusively owned job. The child handle stays valid for
    // AssignProcessToJobObject and Windows keeps the association thereafter.
    unsafe {
        let raw = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if raw.is_null() {
            return Err(FAILED.into());
        }
        let handle = OwnedHandle::from_raw_handle(raw);
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        if SetInformationJobObject(
            raw,
            JobObjectExtendedLimitInformation,
            (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            std::mem::size_of_val(&limits) as u32,
        ) == 0
            || AssignProcessToJobObject(raw, child.as_raw_handle()) == 0
        {
            return Err(FAILED.into());
        }
        Ok(handle)
    }
}
pub struct Tunnel {
    pub host: String,
    child: Child,
    _job: OwnedHandle,
}
impl Drop for Tunnel {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Tunnel {
    pub fn open(root: &Path, port: u16, cancel: &AtomicBool) -> Result<Self, String> {
        let dir = root.join("connector");
        fs::create_dir_all(&dir).map_err(|_| DOWNLOAD)?;
        let bin = connector(&dir, cancel)?;
        if cancel.load(Ordering::Acquire) {
            return Err(CANCELLED.into());
        }
        let mut cmd = Command::new(bin);
        // Keep account configuration and credentials outside the guest process.
        for (k, _) in std::env::vars_os() {
            if k.to_string_lossy().to_uppercase().starts_with("TUNNEL_") {
                cmd.env_remove(k);
            }
        }
        let mut child = cmd
            .current_dir(&dir)
            .env("USERPROFILE", &dir)
            .env("HOME", &dir)
            .args([
                "tunnel",
                "--no-autoupdate",
                "--metrics",
                "127.0.0.1:0",
                "--no-chunked-encoding",
                "--url",
                &format!("http://127.0.0.1:{port}"),
            ])
            .creation_flags(0x0800_0000)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|_| FAILED)?;
        let Ok(job) = attach(&child) else {
            let _ = child.kill();
            let _ = child.wait();
            return Err(FAILED.into());
        };
        let stderr = child.stderr.take().ok_or(FAILED)?;
        let mut tunnel = Self {
            child,
            _job: job,
            host: String::new(),
        };
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                if let Some(host) = hostname(&line) {
                    let _ = tx.send(host);
                }
            }
        });
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(85) {
            if cancel.load(Ordering::Acquire) {
                return Err(CANCELLED.into());
            }
            match rx.recv_timeout(Duration::from_millis(150)) {
                Ok(name) => {
                    tunnel.host = name;
                    return Ok(tunnel);
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                _ => {}
            }
        }
        Err(FAILED.into())
    }
}
pub fn verify(url: &str, cancel: &AtomicBool) -> Result<(), String> {
    let start = Instant::now();
    let agent = ureq::Agent::config_builder()
        .https_only(true)
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(8)))
        .build()
        .new_agent();
    // DNS for a newly allocated temporary address can take several minutes.
    // Keep this address alive while the host continues with the game.
    while start.elapsed() < Duration::from_secs(15 * 60) {
        if cancel.load(Ordering::Acquire) {
            return Err(CANCELLED.into());
        }
        if let Ok(mut response) = agent.get(url).header("Accept-Encoding", "identity").call()
            && let Ok(body) = response
                .body_mut()
                .with_config()
                .limit(128 * 1024)
                .read_to_string()
            && body.contains("AveCorp")
            && body.contains("/join")
        {
            return Ok(());
        }
        let interval = if start.elapsed().as_secs() < 30 { 1 } else { 6 };
        for _ in 0..interval * 4 {
            if cancel.load(Ordering::Acquire) {
                return Err(CANCELLED.into());
            }
            thread::sleep(Duration::from_millis(250));
        }
    }
    Err(FAILED.into())
}
#[cfg(test)]
mod tests {
    #[test]
    fn only_generated_https_hosts() {
        assert_eq!(
            super::hostname("INF |  https://blue-door.trycloudflare.com  |").as_deref(),
            Some("blue-door.trycloudflare.com")
        );
        for bad in [
            "https://a.trycloudflare.com.fake",
            "https://fake.org/a.trycloudflare.com",
            "https://x@a.trycloudflare.com",
            "http://a.trycloudflare.com",
        ] {
            assert_eq!(super::hostname(bad), None);
        }
    }
}
