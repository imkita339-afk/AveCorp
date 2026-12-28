use crate::game::Game;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

type Answers = BTreeMap<String, String>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    pub game: Game,
    pub quiz: usize,
    pub photo: usize,
    pub theme: usize,
    pub slide: usize,
    pub alternate: bool,
    pub fx: bool,
    pub scene: String,
    pub questions: Option<Vec<[String; 2]>>,
    pub folder: Option<PathBuf>,
    pub answers: Answers,
}
impl Default for Session {
    fn default() -> Self {
        Self {
            game: Game::default(),
            quiz: 0,
            photo: 0,
            theme: 0,
            slide: 0,
            alternate: false,
            fx: true,
            scene: "home".into(),
            questions: None,
            folder: None,
            answers: Answers::new(),
        }
    }
}

#[derive(Serialize, Debug)]
pub struct Portrait {
    pub file: String,
    pub key: String,
    pub answer: String,
    #[serde(skip)]
    pub path: PathBuf,
}

pub fn catalog(folder: &Path) -> Vec<Portrait> {
    let labels: Answers = fs::read(folder.join("answers.json"))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    let Ok(items) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut list = Vec::new();
    for item in items.flatten() {
        let path = item.path();
        let file = item.file_name().to_string_lossy().to_string();
        let ext = path
            .extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase();
        if !matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "webp")
            || !item.file_type().is_ok_and(|t| t.is_file())
            || !item.metadata().is_ok_and(|m| m.len() <= 32 * 1024 * 1024)
        {
            continue;
        }
        let Ok(bytes) = fs::read(&path) else { continue };
        if !(bytes.starts_with(b"\xff\xd8\xff")
            || bytes.starts_with(b"\x89PNG\r\n\x1a\n")
            || (bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP")))
        {
            continue;
        }
        list.push(Portrait {
            key: format!("{:x}", Sha256::digest(&bytes)),
            answer: labels.get(&file).cloned().unwrap_or_default(),
            file,
            path,
        });
    }
    list.sort_by_cached_key(|p| p.file.to_lowercase());
    list
}

impl Session {
    pub fn load(dir: &Path) -> Self {
        let file = dir.join("session.json");
        if let Ok(bytes) = fs::read(&file) {
            if let Ok(data) = serde_json::from_slice(&bytes) {
                return data;
            }
            let _ = fs::copy(
                &file,
                dir.join(format!("unreadable-{}.json", rand::random::<u64>())),
            );
        }
        Self::default()
    }
    pub fn save(&self, dir: &Path) -> Result<(), String> {
        let tmp = dir.join(format!(".session-{}.tmp", rand::random::<u64>()));
        let bytes = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        fs::write(&tmp, bytes)
            .and_then(|_| fs::rename(&tmp, dir.join("session.json")))
            .map_err(|_| {
                "Не удалось сохранить игру. Проверьте свободное место и права на папку AveCorp."
                    .into()
            })
    }
    pub fn restart(&mut self) {
        self.game.reset();
        self.quiz = 0;
        self.photo = 0;
        self.theme = 0;
        self.slide = 0;
        self.scene = "home".into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn survives_reopen_and_reset() {
        let tmp = std::env::temp_dir().join(format!("test-avecorp-{}", rand::random::<u64>()));
        fs::create_dir(&tmp).unwrap();
        let mut s = Session::default();
        s.game.set_roster(vec!["Гость".into()]).unwrap();
        s.game.draw(1, vec![]).unwrap();
        s.answers.insert("photo".into(), "hidden".into());
        s.save(&tmp).unwrap();
        s.photo = 4;
        s.save(&tmp).unwrap();
        let mut r = Session::load(&tmp);
        assert_eq!(r.game, s.game);
        assert_eq!(r.photo, 4);
        r.restart();
        assert_eq!(r.game.players[0].turns, 0);
        assert_eq!(r.answers, s.answers);
        assert!(r.game.selected.is_empty());
        fs::remove_file(tmp.join("session.json")).unwrap();
        fs::remove_dir(tmp).unwrap();
    }
}
