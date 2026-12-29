use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Player {
    pub name: String,
    pub turns: u32,
    pub score: i32,
    pub active: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Game {
    pub players: Vec<Player>,
    /// Участие этих игроков уже учтено. Отменить можно только текущий выбор.
    pub selected: Vec<String>,
}

fn clean_name(name: &str) -> String {
    name.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Game {
    /// Appending a late arrival must preserve the current draw and all scores.
    pub fn add(&mut self, raw: &str) -> Result<(), String> {
        let name = clean_name(raw);
        if name.is_empty() || name.chars().count() > 64 || name.chars().any(char::is_control) {
            return Err("Введите имя от 1 до 64 знаков.".into());
        }
        if self.index(&name).is_ok() {
            return Err("Такое имя уже есть. Добавьте инициал или фамилию.".into());
        }
        self.players.push(Player {
            name,
            turns: 0,
            score: 0,
            active: true,
        });
        Ok(())
    }

    pub fn set_roster(&mut self, names: Vec<String>) -> Result<(), String> {
        let previous: HashMap<_, _> = self
            .players
            .iter()
            .map(|p| (p.name.to_lowercase(), p))
            .collect();
        let mut players = Vec::new();
        let mut positions = HashMap::new();
        for raw in names {
            let name = clean_name(&raw);
            if name.is_empty() {
                continue;
            }
            if name.chars().count() > 64 || name.chars().any(char::is_control) {
                return Err("В имени допустимо до 64 печатных символов.".into());
            }
            let key = name.to_lowercase();
            let old = previous.get(&key);
            if positions.insert(key, players.len()).is_some() {
                return Err(format!(
                    "Имя «{name}» повторяется. Добавьте фамилию или инициал."
                ));
            }
            players.push(Player {
                name,
                turns: old.map_or(0, |p| p.turns),
                score: old.map_or(0, |p| p.score),
                active: old.is_none_or(|p| p.active),
            });
        }
        self.selected = self
            .selected
            .iter()
            .filter_map(|s| positions.get(&s.to_lowercase()))
            .map(|&i| players[i].name.clone())
            .collect();
        self.players = players;
        Ok(())
    }

    fn index(&self, name: &str) -> Result<usize, String> {
        let key = clean_name(name).to_lowercase();
        self.players
            .iter()
            .position(|p| p.name.to_lowercase() == key)
            .ok_or_else(|| "Участника нет в списке.".into())
    }

    pub fn toggle(&mut self, name: &str) -> Result<(), String> {
        let i = self.index(name)?;
        self.players[i].active = !self.players[i].active;
        Ok(())
    }

    pub fn draw(&mut self, count: usize, volunteers: Vec<String>) -> Result<(), String> {
        if count == 0 || volunteers.len() > count {
            return Err("Проверьте размер команды и число добровольцев.".into());
        }
        let mut available: Vec<_> = (0..self.players.len())
            .filter(|&i| self.players[i].active)
            .collect();
        if available.len() < count {
            return Err(format!(
                "Не хватает участников. Сейчас в игре {} из необходимых {count}.",
                available.len()
            ));
        }

        let mut chosen = Vec::with_capacity(count);
        for name in volunteers {
            let i = self.index(&name)?;
            let pos = available
                .iter()
                .position(|&id| id == i)
                .ok_or_else(|| "Доброволец уже выбран или пропускает раунд.".to_owned())?;
            chosen.push(available.swap_remove(pos));
        }

        // Стабильная сортировка сохраняет случайный порядок при равном числе выходов.
        available.shuffle(&mut rand::rng());
        available.sort_by_key(|&i| self.players[i].turns);
        chosen.extend(available.into_iter().take(count - chosen.len()));
        if chosen.iter().any(|&i| self.players[i].turns == u32::MAX) {
            return Err("Достигнут предел числа выходов. Начните игру заново.".into());
        }
        self.selected.clear();
        for i in chosen {
            self.players[i].turns += 1;
            self.selected.push(self.players[i].name.clone());
        }
        Ok(())
    }

    pub fn undo_draw(&mut self) -> Result<(), String> {
        if self.selected.is_empty() {
            return Err("Сейчас нет выбора для отмены.".into());
        }
        let mut indices = HashSet::new();
        for name in &self.selected {
            let i = self.index(name)?;
            if self.players[i].turns == 0 || !indices.insert(i) {
                return Err("Не удалось восстановить число выходов.".into());
            }
        }
        for i in indices {
            self.players[i].turns -= 1;
        }
        self.clear_selection();
        Ok(())
    }

    pub fn award(&mut self, name: &str, delta: i32) -> Result<(), String> {
        if !matches!(delta, -1 | 1) {
            return Err("За раз можно добавить или снять один балл.".into());
        }
        let i = self.index(name)?;
        self.players[i].score = self.players[i]
            .score
            .checked_add(delta)
            .ok_or_else(|| "Достигнут предел счёта.".to_owned())?;
        Ok(())
    }

    pub fn clear_selection(&mut self) {
        self.selected.clear();
    }

    pub fn reset(&mut self) {
        self.clear_selection();
        for p in &mut self.players {
            p.turns = 0;
            p.score = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn late_guest_keeps_round_and_gets_a_turn() {
        let mut game = Game::default();
        game.add("А").unwrap();
        game.draw(1, vec![]).unwrap();
        game.award("А", 1).unwrap();
        game.add("  Дима   В. ").unwrap();
        assert!(game.add("дИМА В.").is_err());
        assert!(game.add("  ").is_err());
        assert_eq!(game.selected, ["А"]);
        assert_eq!(game.players[0].score, 1);
        game.draw(1, vec![]).unwrap();
        assert_eq!(game.selected, ["Дима В."]);
    }
    use super::*;

    fn names(raw: &str) -> Vec<String> {
        raw.split(',').map(String::from).collect()
    }

    fn game() -> Game {
        let mut g = Game::default();
        g.set_roster(names("Аня,Борис,Вера,Глеб,Даша,Егор,Женя"))
            .unwrap();
        g
    }

    #[test]
    fn everyone_gets_a_turn_before_a_repeat() {
        let mut g = game();
        let mut seen = HashSet::new();
        for _ in 0..g.players.len() {
            g.draw(1, vec![]).unwrap();
            assert!(seen.insert(g.selected[0].clone()));
        }
        assert!(g.players.iter().all(|p| p.turns == 1));
    }

    #[test]
    fn mixed_team_sizes_stay_balanced_and_skip_inactive_players() {
        let mut g = game();
        g.toggle("Глеб").unwrap();
        for count in [1, 4, 4, 2, 1, 6].into_iter().cycle().take(120) {
            g.draw(count, vec![]).unwrap();
            assert_eq!(g.selected.len(), count);
            assert_eq!(g.selected.iter().collect::<HashSet<_>>().len(), count);
            assert!(!g.selected.iter().any(|s| s == "Глеб"));
            let turns = g.players.iter().filter(|p| p.active).map(|p| p.turns);
            assert!(turns.clone().max().unwrap() - turns.min().unwrap() <= 1);
        }
        assert_eq!(g.players[3].turns, 0);
    }

    #[test]
    fn volunteers_can_repeat_but_the_draw_lets_others_catch_up() {
        let mut g = game();
        g.draw(2, names("Аня,Вера")).unwrap();
        g.draw(4, names("Вера")).unwrap();
        assert_eq!(g.selected[0], "Вера");
        assert_eq!(g.players[2].turns, 2);
        assert!(!g.selected.iter().any(|s| s == "Аня"));
        g.draw(2, vec![]).unwrap();
        assert!(g.players.iter().all(|p| p.turns > 0));
    }

    #[test]
    fn invalid_changes_are_atomic() {
        let mut g = game();
        g.toggle("Глеб").unwrap();
        g.draw(1, names("Вера")).unwrap();
        let snapshot = g.clone();
        assert!(g.set_roster(names("Борис, Аня, аНя ")).is_err());
        assert!(g.set_roster(vec!["Ж".repeat(65)]).is_err());
        assert!(g.toggle("Коля").is_err());
        assert!(g.draw(0, vec![]).is_err());
        assert!(g.draw(7, vec![]).is_err());
        assert!(g.draw(1, names("Аня,Вера")).is_err());
        for bad in ["Аня,аня", "Аня,Глеб", "Аня,Олег"] {
            assert!(g.draw(4, names(bad)).is_err());
        }
        assert!(g.award("Аня", 3).is_err());
        assert_eq!(g, snapshot);
    }

    #[test]
    fn edit_keeps_history_and_undo_only_reverts_latest_draw() {
        let mut g = game();
        g.draw(1, names("Аня")).unwrap();
        g.draw(2, names("Аня,Глеб")).unwrap();
        g.award("Аня", 1).unwrap();
        g.toggle("Глеб").unwrap();
        g.set_roster(names("Глеб,, аНя ,  Оля   В.  ")).unwrap();
        assert_eq!(g.selected, names("аНя,Глеб"));
        assert!(!g.players[0].active);
        assert_eq!(g.players[2].name, "Оля В.");
        assert!(g.players[2].active);
        g.undo_draw().unwrap();
        assert_eq!(g.players[1].turns, 1);
        assert_eq!(g.players[1].score, 1);
        assert!(g.undo_draw().is_err());
        g.award("Аня", -1).unwrap();
        assert_eq!(g.players[1].score, 0);
    }

    #[test]
    fn clearing_and_reset_have_different_effects() {
        let mut g = game();
        g.toggle("Глеб").unwrap();
        g.draw(1, names("Аня")).unwrap();
        g.award("Аня", 1).unwrap();
        g.clear_selection();
        assert!(g.undo_draw().is_err());
        assert_eq!(g.players[0].turns, 1);
        g.reset();
        assert!(g.selected.is_empty());
        assert_eq!(g.players.len(), 7);
        assert!(!g.players[3].active);
        assert!(g.players.iter().all(|p| p.turns == 0 && p.score == 0));
    }

    #[test]
    fn invalid_saved_state_cannot_underflow_or_overflow() {
        let mut g = game();
        g.players[0].turns = u32::MAX;
        g.players[1].score = i32::MIN;
        g.selected = names("Аня,Аня");
        let snapshot = g.clone();
        assert!(g.draw(2, names("Вера,Аня")).is_err());
        assert!(g.award("Борис", -1).is_err());
        assert!(g.undo_draw().is_err());
        assert_eq!(g, snapshot);
    }
}
