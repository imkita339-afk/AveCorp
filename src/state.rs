use crate::{deck, game::Game};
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
    pub lot: usize,
    pub bids: BTreeMap<String, u32>,
    pub winners: Vec<String>,
    pub settled: bool,
    pub photo: usize,
    pub theme: usize,
    pub length: usize,
    pub mix: bool,
    #[serde(default)]
    pub deck: Vec<String>,
    pub slide: usize,
    pub fx: bool,
    pub scene: String,
    pub folder: Option<PathBuf>,
    pub answers: Answers,
}
impl Default for Session {
    fn default() -> Self {
        Self {
            game: Game::default(),
            lot: 0,
            bids: BTreeMap::new(),
            winners: Vec::new(),
            settled: false,
            photo: 0,
            theme: 0,
            length: 8,
            mix: false,
            deck: deck::TOPICS[0].cards.to_vec(),
            slide: 0,
            fx: true,
            scene: "home".into(),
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
    pub fn valid_scene(scene: &str) -> bool {
        matches!(
            scene,
            "home" | "photo" | "pitch" | "scores" | "pause" | "price" | "taboo" | "mood"
        )
    }

    pub fn new_round(&mut self, theme: usize, length: usize, mix: bool) -> Result<(), String> {
        let deck = deck::build(theme, length, mix, &self.deck)?;
        self.theme = theme;
        self.length = length;
        self.mix = mix;
        self.deck = deck;
        self.slide = 0;
        Ok(())
    }

    fn restore(mut self) -> Self {
        self.sync_bids();
        if !Self::valid_scene(&self.scene) {
            self.scene = "home".into();
            self.game.clear_selection();
        }
        if !deck::valid(self.theme, self.length, self.mix, &self.deck) {
            // У старых сохранений нет колоды. Никогда не продолжаем показ с
            // прежнего номера на заново собранных слайдах.
            self.deck.clear();
            if self.theme >= deck::TOPICS.len() {
                self.theme = 0;
            }
            if !deck::supported_length(self.length) {
                self.length = 8;
            }
            if self.new_round(self.theme, self.length, self.mix).is_err() {
                self.restart_deck();
            }
        }
        if self.scene != "pitch" || self.slide > self.deck.len() + 1 {
            self.slide = 0;
        }
        self
    }

    pub fn load(dir: &Path) -> Self {
        let file = dir.join("session.json");
        if let Ok(bytes) = fs::read(&file) {
            if let Ok(data) = serde_json::from_slice::<Self>(&bytes) {
                return data.restore();
            }
            let _ = fs::copy(
                &file,
                dir.join(format!("unreadable-{}.json", rand::random::<u64>())),
            );
            // Повреждение настроек одного конкурса не должно стоить команде очков.
            if let Ok(serde_json::Value::Object(mut saved)) = serde_json::from_slice(&bytes) {
                for key in ["theme", "length", "mix", "deck", "slide", "scene"] {
                    saved.remove(key);
                }
                if let Ok(mut data) = serde_json::from_value::<Self>(saved.clone().into()) {
                    data.game.clear_selection();
                    return data.restore();
                }
                for key in ["lot", "bids", "winners", "settled"] {
                    saved.remove(key);
                }
                if let Ok(mut data) = serde_json::from_value::<Self>(saved.into()) {
                    data.game.clear_selection();
                    return data.restore();
                }
            }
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
    fn restart_deck(&mut self) {
        self.theme = 0;
        self.length = 8;
        self.mix = false;
        self.deck = deck::TOPICS[0].cards.to_vec();
        self.slide = 0;
    }

    pub fn restart(&mut self) {
        self.game.reset();
        self.clear_lot(0);
        self.photo = 0;
        self.restart_deck();
        self.scene = "home".into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_session_keeps_participation_scores_and_portrait_answers() {
        let legacy = serde_json::json!({
            "scene":"quiz", "quiz":4, "questions":[["q","a"]], "alternate":true,
            "theme":2, "slide":3, "photo":5, "answers":{"portrait-1":"ответ"},
            "game":{"players":[{"name":"Игрок 1","turns":3,"score":2,"active":true}],"selected":["Игрок 1"]}
        });
        let s = serde_json::from_value::<Session>(legacy).unwrap().restore();
        assert_eq!(s.scene, "home");
        assert!(s.game.selected.is_empty());
        assert_eq!(s.game.players[0].turns, 3);
        assert_eq!(s.game.players[0].score, 2);
        assert_eq!(s.answers["portrait-1"], "ответ");
        assert_eq!(s.photo, 5);
        assert_eq!(s.lot, 0);
        assert!(!s.settled);
        assert!(s.bids.is_empty() && s.winners.is_empty());
        assert_eq!((s.theme, s.length, s.mix, s.slide), (2, 8, false, 0));
        assert_eq!(s.deck, deck::TOPICS[2].cards);
        let saved = serde_json::to_value(s).unwrap();
        assert!(saved.get("questions").is_none());
        assert!(saved.get("quiz").is_none());
    }

    #[test]
    fn damaged_or_missing_deck_cannot_resume_on_a_different_slide() {
        for data in [
            serde_json::json!({"scene":"pitch","slide":3}),
            serde_json::json!({"scene":"pitch","slide":1,"theme":999,"length":100}),
            serde_json::json!({"scene":"pitch","slide":1,"deck":["missing"]}),
        ] {
            let s = serde_json::from_value::<Session>(data).unwrap().restore();
            assert_eq!(s.slide, 0);
            assert!(deck::valid(s.theme, s.length, s.mix, &s.deck));
        }
    }

    #[test]
    fn changing_round_keeps_speakers_and_relaunch_keeps_slide_order() {
        let mut s = Session {
            scene: "pitch".into(),
            ..Session::default()
        };
        s.game
            .set_roster(["А", "Б", "В", "Г"].map(String::from).to_vec())
            .unwrap();
        s.game.draw(4, vec![]).unwrap();
        let team = s.game.clone();
        s.new_round(9, 12, true).unwrap();
        assert_eq!(s.game, team);
        for index in [1, 12, 13, 8] {
            s.slide = index;
            let data = serde_json::to_vec(&s).unwrap();
            let r = serde_json::from_slice::<Session>(&data).unwrap().restore();
            assert_eq!(r.slide, index);
            assert_eq!(r.deck, s.deck);
            assert_eq!(r.game, team);
        }
        assert!(s.new_round(0, 5, true).is_err());
        assert_eq!(s.slide, 8);
        s.slide = 14;
        s = s.restore();
        assert_eq!(s.slide, 0);
        s.new_round(2, 4, false).unwrap();
        assert_eq!(s.game, team);
        assert_eq!(s.deck, deck::TOPICS[2].cards[..4]);
    }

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
