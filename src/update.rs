//! The UI may request a check or an install, but never supplies a URL or command.
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{self, Read},
    os::windows::fs::OpenOptionsExt,
    process::Command,
    time::Duration,
};

const REPO: &str = "imkita339-afk/AveCorp";
const INSTALLER: &str = "AveCorp-Setup.exe";
const MAX_SIZE: u64 = 256 * 1024 * 1024;
const NETWORK: &str = "Нет связи с GitHub. Проверьте подключение и повторите позже.";
const INVALID: &str =
    "Проверьте выпуск на GitHub. Установщик или его контрольная сумма недоступны.";

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
    digest: Option<String>,
}

struct Update {
    version: Version,
    size: u64,
    digest: String,
}

fn select(release: Release, current: &Version) -> Result<Option<Update>, String> {
    if release.draft || release.prerelease {
        return Ok(None);
    }
    let tag = release.tag_name.strip_prefix('v').ok_or(INVALID)?;
    let version = Version::parse(tag).map_err(|_| INVALID)?;
    if !version.pre.is_empty() || !version.build.is_empty() || &version <= current {
        return Ok(None);
    }
    let asset = release
        .assets
        .into_iter()
        .find(|x| x.name == INSTALLER)
        .ok_or(INVALID)?;
    let digest = asset
        .digest
        .as_deref()
        .and_then(|d| d.strip_prefix("sha256:"))
        .ok_or(INVALID)?;
    if !(1..=MAX_SIZE).contains(&asset.size)
        || digest.len() != 64
        || !digest.bytes().all(|c| c.is_ascii_hexdigit())
    {
        return Err(INVALID.into());
    }
    Ok(Some(Update {
        version,
        size: asset.size,
        digest: digest.to_ascii_lowercase(),
    }))
}

fn client(timeout: u64) -> ureq::Agent {
    ureq::Agent::config_builder()
        .user_agent(concat!("AveCorp/", env!("CARGO_PKG_VERSION")))
        .https_only(true)
        .timeout_global(Some(Duration::from_secs(timeout)))
        .build()
        .into()
}

fn latest() -> Result<Option<Update>, String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let mut response = match client(12)
        .get(url)
        .header("Accept", "application/vnd.github+json")
        .call()
    {
        Ok(response) => response,
        // A public repo with no published releases returns 404.
        Err(ureq::Error::StatusCode(404)) => return Ok(None),
        Err(ureq::Error::StatusCode(403 | 429)) => {
            return Err("GitHub временно ограничил запросы. Проверьте обновления позже.".into());
        }
        Err(_) => return Err(NETWORK.into()),
    };
    let release = response
        .body_mut()
        .with_config()
        .limit(2 * 1024 * 1024)
        .read_json()
        .map_err(|_| INVALID)?;
    select(
        release,
        &Version::parse(env!("CARGO_PKG_VERSION")).map_err(|_| INVALID)?,
    )
}

pub fn check() -> Result<Option<String>, String> {
    latest().map(|u| u.map(|u| u.version.to_string()))
}

fn verify(mut reader: impl Read, update: &Update) -> io::Result<bool> {
    let mut hash = Sha256::new();
    let size = io::copy(&mut reader, &mut hash)?;
    Ok(size == update.size && format!("{:x}", hash.finalize()) == update.digest)
}

pub fn install() -> Result<(), String> {
    let update = latest()?.ok_or("Более свежей версии пока нет.")?;
    let url = format!(
        "https://github.com/{REPO}/releases/download/v{}/{INSTALLER}",
        update.version
    );
    let response = client(240).get(url).call().map_err(|_| NETWORK)?;
    let mut source = response.into_body().into_reader().take(update.size + 1);
    let path = std::env::temp_dir().join(format!("AveCorp-{:032x}.exe", rand::random::<u128>()));
    let disk_error = "Не удалось записать обновление. Проверьте свободное место.";
    let mut file = File::create_new(&path).map_err(|_| disk_error)?;
    let result = (|| -> Result<(), String> {
        io::copy(&mut source, &mut file).map_err(|_| "Загрузка прервалась. Попробуйте ещё раз.")?;
        drop(file);
        // Keep the verified file locked against modification/removal until CreateProcess.
        let locked = File::options()
            .read(true)
            .share_mode(1)
            .open(&path)
            .map_err(|_| disk_error)?;
        if !verify(&locked, &update).map_err(|_| disk_error)? {
            return Err(
                "Контрольная сумма или размер файла не совпали. Установка отменена.".into(),
            );
        }
        Command::new(&path)
            .args(["/SILENT", "/NORESTART", "/AVECORPUPDATE=1"])
            .spawn()
            .map_err(|_| "Windows не удалось запустить установщик обновления.")?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(path);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(tag: &str) -> Release {
        Release {
            tag_name: tag.into(),
            draft: false,
            prerelease: false,
            assets: vec![Asset {
                name: INSTALLER.into(),
                size: 3,
                digest: Some(format!("sha256:{:x}", Sha256::digest(b"abc"))),
            }],
        }
    }

    #[test]
    fn only_new_stable_versions() {
        let current = Version::new(1, 2, 0);
        for tag in ["v0.9.9", "v1.2.0", "v1.2.0+build", "v1.3.0-rc.1"] {
            assert!(select(release(tag), &current).unwrap().is_none());
        }
        let mut draft = release("v1.10.0");
        draft.draft = true;
        assert!(select(draft, &current).unwrap().is_none());
        assert!(select(release("v2.0.0/../bad"), &current).is_err());
        assert!(select(release("v1.10.0"), &current).unwrap().is_some());
    }

    #[test]
    fn requires_public_installer_and_valid_metadata() {
        let current = Version::new(1, 0, 0);
        let mut private = release("v1.1.0");
        private.assets[0].name = "AveCorp-Event-Setup.exe".into();
        assert!(select(private, &current).is_err());
        let mut oversized = release("v1.1.0");
        oversized.assets[0].size = MAX_SIZE + 1;
        assert!(select(oversized, &current).is_err());
        let mut unsigned = release("v1.1.0");
        unsigned.assets[0].digest = None;
        assert!(select(unsigned, &current).is_err());
    }

    #[test]
    fn verifies_bytes_and_size() {
        let mut update = select(release("v2.0.0"), &Version::new(1, 0, 0))
            .unwrap()
            .unwrap();
        assert!(verify(&b"abc"[..], &update).unwrap());
        assert!(!verify(&b"aXc"[..], &update).unwrap());
        update.size = 4;
        assert!(!verify(&b"abc"[..], &update).unwrap());
    }
}
