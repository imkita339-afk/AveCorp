use crate::state::Session;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::BTreeMap, sync::LazyLock};

const MAX_BID: u32 = 999_999_999;

#[derive(Serialize, Deserialize)]
pub struct Product {
    title: String,
    detail: String,
    price: u32,
    market: String,
    url: String,
    #[serde(default)]
    hint: String,
    #[serde(default)]
    image: Option<usize>,
}

pub static PRODUCTS: LazyLock<Vec<Product>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../ui/products.json")).expect("Проверьте ui/products.json")
});

fn closest(bids: &BTreeMap<String, u32>, price: u32) -> Vec<String> {
    let best = bids.values().map(|bid| bid.abs_diff(price)).min();
    bids.iter()
        .filter(|(_, bid)| Some(bid.abs_diff(price)) == best)
        .map(|(name, _)| name.clone())
        .collect()
}

impl Session {
    fn product(&self, index: usize) -> Result<&'static Product, String> {
        if self.scene != "price" || self.lot != index {
            return Err("Этот лот уже не на экране.".into());
        }
        PRODUCTS.get(index).ok_or_else(|| "Лот не найден.".into())
    }

    pub fn clear_lot(&mut self, index: usize) {
        self.lot = index;
        self.bids.clear();
        self.winners.clear();
        self.settled = false;
    }

    /// Раскрытый результат остаётся снимком на момент подсчёта, даже если
    /// ведущий позднее поменяет список гостей.
    pub fn sync_bids(&mut self) {
        if self.lot >= PRODUCTS.len() {
            self.clear_lot(0);
            return;
        }
        self.bids.retain(|_, bid| *bid <= MAX_BID);
        if self.settled {
            self.winners = closest(&self.bids, PRODUCTS[self.lot].price);
            return;
        }
        self.winners.clear();
        let old: BTreeMap<_, _> = std::mem::take(&mut self.bids)
            .into_iter()
            .map(|(name, bid)| (name.to_lowercase(), bid))
            .collect();
        for player in self.game.players.iter().filter(|p| p.active) {
            if let Some(&bid) = old.get(&player.name.to_lowercase()) {
                self.bids.insert(player.name.clone(), bid);
            }
        }
    }

    pub fn submit_bids(
        &mut self,
        index: usize,
        values: BTreeMap<String, Value>,
        reveal: bool,
    ) -> Result<(), String> {
        let price = self.product(index)?.price;
        if self.settled {
            return Err("Цена уже открыта. Баллы за этот лот начислены.".into());
        }
        let mut bids = BTreeMap::new();
        for player in self.game.players.iter().filter(|p| p.active) {
            let Some(value) = values.get(&player.name) else {
                continue;
            };
            let amount = value
                .as_u64()
                .filter(|&n| n <= u64::from(MAX_BID))
                .ok_or("Введите целое число от 0 до 999 999 999 рублей.")?;
            bids.insert(player.name.clone(), amount as u32);
        }
        if reveal {
            if bids.is_empty() {
                return Err("Примите хотя бы одну ставку или пропустите лот.".into());
            }
            let winners = closest(&bids, price);
            // Сначала проверяем всю ничью. Если хотя бы одному игроку нельзя
            // добавить балл, ни его соперники, ни сам лот не меняются.
            let mut scored = self.game.clone();
            for name in &winners {
                scored.award(name, 1)?;
            }
            self.game = scored;
            self.winners = winners;
            self.settled = true;
        }
        self.bids = bids;
        Ok(())
    }

    pub fn advance_lot(&mut self, index: usize, skip: bool) -> Result<(), String> {
        self.product(index)?;
        if skip && self.settled {
            return Err("Цена уже открыта. Перейдите к следующему лоту.".into());
        }
        if !skip && !self.settled {
            return Err("Сначала откройте цену или пропустите лот.".into());
        }
        self.clear_lot((index + 1) % PRODUCTS.len());
        Ok(())
    }

    pub fn open_source(&self, index: usize) -> Result<(), String> {
        let item = self.product(index)?;
        if !self.settled {
            return Err("Сначала откройте цену.".into());
        }
        if !valid_link(&item.url) {
            return Err("У этого лота нет доступной ссылки.".into());
        }
        open_browser(&item.url)
    }
}

fn valid_link(url: &str) -> bool {
    if let Some(id) = url
        .strip_prefix("https://www.wildberries.ru/catalog/")
        .and_then(|s| s.strip_suffix("/detail.aspx"))
    {
        return (3..=12).contains(&id.len()) && id.bytes().all(|c| c.is_ascii_digit());
    }
    url.strip_prefix("https://www.livemaster.ru/item/")
        .is_some_and(|slug| {
            slug.as_bytes().first().is_some_and(u8::is_ascii_digit)
                && slug.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
        })
}

#[cfg(windows)]
fn open_browser(url: &str) -> Result<(), String> {
    use std::{ffi::c_void, ptr};
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn ShellExecuteW(
            hwnd: *mut c_void,
            operation: *const u16,
            file: *const u16,
            parameters: *const u16,
            directory: *const u16,
            show: i32,
        ) -> *mut c_void;
    }
    let verb: Vec<_> = "open\0".encode_utf16().collect();
    let target: Vec<_> = url.encode_utf16().chain([0]).collect();
    // SAFETY: Обе строки UTF-16 завершены нулём и живы до конца вызова.
    // URL берётся только из встроенного каталога. Параметры командной строки отсутствуют.
    let result = unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            verb.as_ptr(),
            target.as_ptr(),
            ptr::null(),
            ptr::null(),
            1,
        )
    };
    if result as isize > 32 {
        Ok(())
    } else {
        Err("Не удалось открыть ссылку. Проверьте браузер по умолчанию.".into())
    }
}

#[cfg(not(windows))]
fn open_browser(_: &str) -> Result<(), String> {
    Err("Открытие ссылки поддерживается в Windows.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn price_scene() -> Session {
        let mut s = Session {
            scene: "price".into(),
            ..Session::default()
        };
        s.game
            .set_roster(["А", "Б", "В"].map(String::from).to_vec())
            .unwrap();
        s
    }

    fn bids(data: Value) -> BTreeMap<String, Value> {
        serde_json::from_value(data).unwrap()
    }

    #[test]
    fn price_distance_is_symmetric_even_at_the_edges() {
        let values = BTreeMap::from([("А".into(), 98), ("Б".into(), 102), ("В".into(), MAX_BID)]);
        assert_eq!(closest(&values, 100), ["А", "Б"]);
        assert_eq!(closest(&values, 0), ["А"]);
        assert_eq!(closest(&values, MAX_BID), ["В"]);
    }

    #[test]
    fn only_active_guests_win_once_and_keep_their_turns() {
        let mut s = price_scene();
        s.game.toggle("В").unwrap();
        s.game.draw(1, vec!["Б".into()]).unwrap();
        let before = s.game.clone();
        let values =
            bids(json!({"А":1, "Б":1, "В":PRODUCTS[0].price, "Нет в списке":PRODUCTS[0].price}));
        s.submit_bids(0, values.clone(), false).unwrap();
        assert_eq!(s.bids.len(), 2);
        assert_eq!(s.game, before);
        assert!(s.winners.is_empty());
        s.submit_bids(0, values.clone(), true).unwrap();
        assert_eq!(s.winners, ["А", "Б"]);
        assert_eq!(s.game.selected, before.selected);
        assert_eq!(
            s.game.players.iter().map(|p| p.turns).collect::<Vec<_>>(),
            [0, 1, 0]
        );
        assert_eq!(
            s.game.players.iter().map(|p| p.score).collect::<Vec<_>>(),
            [1, 1, 0]
        );
        let after = s.game.clone();
        assert!(s.submit_bids(0, values, true).is_err());
        assert!(s.submit_bids(0, BTreeMap::new(), false).is_err());
        assert_eq!(s.game, after);
        s.game.toggle("А").unwrap();
        s.sync_bids();
        assert_eq!(s.winners, ["А", "Б"]);
        assert_eq!(s.bids.len(), 2);
    }

    #[test]
    fn invalid_bids_and_score_overflow_leave_the_lot_unchanged() {
        let mut s = price_scene();
        s.submit_bids(0, bids(json!({"А":0,"Б":MAX_BID})), false)
            .unwrap();
        let previous = s.bids.clone();
        for invalid in [
            json!(-1),
            json!(1.5),
            json!(1_000_000_000),
            json!("100"),
            Value::Null,
        ] {
            assert!(
                s.submit_bids(0, bids(json!({"А":5,"Б":invalid})), true)
                    .is_err()
            );
        }
        assert!(s.submit_bids(0, BTreeMap::new(), true).is_err());
        s.game.players[1].score = i32::MAX;
        assert!(s.submit_bids(0, bids(json!({"А":5,"Б":5})), true).is_err());
        assert!(!s.settled);
        assert!(s.winners.is_empty());
        assert_eq!(s.game.players[0].score, 0);
        assert_eq!(s.bids, previous);
    }

    #[test]
    fn pending_bids_follow_active_roster_only() {
        let mut s = price_scene();
        s.submit_bids(0, bids(json!({"А":10,"Б":12,"В":20})), false)
            .unwrap();
        s.game.toggle("Б").unwrap();
        s.sync_bids();
        s.game
            .set_roster(vec!["а".into(), "Б".into(), "Г".into()])
            .unwrap();
        s.sync_bids();
        assert_eq!(s.bids, BTreeMap::from([("а".into(), 10)]));
        s.game.toggle("Б").unwrap();
        s.sync_bids();
        assert!(!s.bids.contains_key("Б"));
    }

    #[test]
    fn next_and_skip_guard_current_lot_and_wrap() {
        let mut s = price_scene();
        assert!(s.advance_lot(0, false).is_err());
        assert!(s.open_source(0).is_err());
        assert!(s.advance_lot(1, true).is_err());
        s.submit_bids(0, bids(json!({"А":1})), false).unwrap();
        s.advance_lot(0, true).unwrap();
        assert_eq!(s.lot, 1 % PRODUCTS.len());
        assert!(s.bids.is_empty() && s.winners.is_empty());
        assert_eq!(s.game.players[0].score, 0);
        let last = PRODUCTS.len() - 1;
        s.clear_lot(last);
        s.submit_bids(last, bids(json!({"А":1})), true).unwrap();
        assert!(s.open_source(last + 1).is_err());
        assert!(s.advance_lot(last, true).is_err());
        s.advance_lot(last, false).unwrap();
        assert_eq!(s.lot, 0);
        assert!(!s.settled && s.bids.is_empty() && s.winners.is_empty());
        assert_eq!(s.game.players[0].score, 1);
        s.scene = "home".into();
        assert!(s.submit_bids(0, bids(json!({"А":1})), true).is_err());
    }

    #[test]
    fn reopening_locks_settled_lot_and_restart_clears_it() {
        let dir = std::env::temp_dir().join(format!("avecorp-lot-{}", rand::random::<u64>()));
        std::fs::create_dir(&dir).unwrap();
        let mut s = price_scene();
        let last = PRODUCTS.len() - 1;
        s.clear_lot(last);
        let values = bids(json!({"Б": 12}));
        s.submit_bids(last, values.clone(), false).unwrap();
        s.save(&dir).unwrap();
        let mut r = Session::load(&dir);
        assert_eq!(r.scene, "price");
        assert_eq!(r.lot, last);
        assert_eq!(r.bids, s.bids);
        r.submit_bids(last, values.clone(), true).unwrap();
        r.save(&dir).unwrap();
        let mut r = Session::load(&dir);
        assert!(r.settled);
        assert_eq!(r.winners, ["Б"]);
        assert!(r.submit_bids(last, values, true).is_err());
        assert_eq!(r.game.players[1].score, 1);
        r.restart();
        assert_eq!(r.lot, 0);
        assert!(!r.settled && r.winners.is_empty() && r.bids.is_empty());
        assert_eq!(r.game.players[1].score, 0);
        std::fs::remove_file(dir.join("session.json")).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn wb_images_hints_and_links_are_complete() {
        use std::collections::HashSet;
        let mut links = HashSet::new();
        let mut images = HashSet::new();
        for p in PRODUCTS.iter() {
            assert!(links.insert(&p.url));
            assert!(!p.hint.is_empty() && p.price > 0);
            if p.market == "Wildberries" {
                let i = p.image.expect("Товар без фотографии");
                assert!(images.insert(i));
                let data = crate::goods::FILES[i];
                assert!(data.starts_with(b"RIFF") && data.get(8..12) == Some(b"WEBP"));
                assert!(p.url.starts_with("https://www.wildberries.ru/catalog/"));
            }
        }
        assert_eq!(images.len(), 50);
        assert_eq!(images.len(), crate::goods::FILES.len());
    }
    #[test]
    fn only_catalog_https_links_are_eligible() {
        assert!(!PRODUCTS.is_empty());
        for item in PRODUCTS.iter() {
            assert!(valid_link(&item.url), "Проверьте ссылку для {}", item.title);
            assert!(item.price <= MAX_BID);
        }
        for link in [
            "file:///tmp",
            "https://127.0.0.1/x",
            "https://example.com/\0text",
            "https://user@site.org/x",
            "https://site.org/ a",
        ] {
            assert!(!valid_link(link));
        }
    }
}
