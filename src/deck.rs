use rand::{Rng, seq::SliceRandom};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, sync::LazyLock};

#[derive(Serialize, Deserialize)]
pub struct Topic {
    title: String,
    prompt: String,
    pub cards: [String; 8],
}

pub static TOPICS: LazyLock<Vec<Topic>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../ui/decks.json")).expect("Проверьте формат ui/decks.json")
});

pub fn supported_length(length: usize) -> bool {
    matches!(length, 4 | 8 | 12)
}

fn fixed_cards(theme: usize, length: usize, mix: bool) -> Option<&'static [String]> {
    let cards = &TOPICS.get(theme)?.cards;
    let fixed = if mix { 0 } else { length.min(cards.len()) };
    supported_length(length).then_some(&cards[..fixed])
}

pub fn build(
    theme: usize,
    length: usize,
    mix: bool,
    previous: &[String],
) -> Result<Vec<String>, String> {
    let fixed = fixed_cards(theme, length, mix).ok_or("Проверьте тему и число слайдов.")?;
    let mut deck = fixed.to_vec();
    if deck.len() == length {
        return Ok(deck);
    }

    // Убираем и обязательные слайды этой темы, и всю предыдущую презентацию.
    let mut pool: Vec<_> = TOPICS
        .iter()
        .flat_map(|t| &t.cards)
        .filter(|id| !fixed.contains(id) && !previous.contains(id))
        .collect();
    let mut rng = rand::rng();
    pool.shuffle(&mut rng);
    while deck.len() < length {
        let start = deck.len();
        let charts = rng.random_range(1..=2);
        for slot in 0..4 {
            let i = pool
                .iter()
                .position(|id| {
                    if slot < charts {
                        id.starts_with('c')
                    } else if slot == charts {
                        id.starts_with('p')
                    } else {
                        !id.starts_with('c')
                    }
                })
                .ok_or("Недостаточно слайдов для новой презентации.")?;
            deck.push(pool.swap_remove(i).clone());
        }
        deck[start..].shuffle(&mut rng);
    }
    Ok(deck)
}

/// Сохранённый порядок используем только для целой колоды из текущего каталога.
pub fn valid(theme: usize, length: usize, mix: bool, deck: &[String]) -> bool {
    let Some(fixed) = fixed_cards(theme, length, mix) else {
        return false;
    };
    let mut seen = HashSet::new();
    deck.len() == length
        && deck.starts_with(fixed)
        && deck
            .iter()
            .all(|id| seen.insert(id) && TOPICS.iter().any(|t| t.cards.contains(id)))
        && deck[fixed.len()..].chunks(4).all(|block| {
            let charts = block.iter().filter(|id| id.starts_with('c')).count();
            (1..=2).contains(&charts) && block.iter().any(|id| id.starts_with('p'))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_has_each_slide_once() {
        let expected: HashSet<_> = [('p', 35), ('c', 30), ('j', 15)]
            .into_iter()
            .flat_map(|(kind, count)| (0..count).map(move |i| format!("{kind}{i}")))
            .collect();
        let actual: HashSet<_> = TOPICS
            .iter()
            .flat_map(|t| t.cards.iter().cloned())
            .collect();
        assert_eq!(TOPICS.len(), 10);
        assert_eq!(actual, expected);
        assert_eq!(TOPICS[0].cards[..4], ["p0", "c0", "p1", "p2"]);
    }

    #[test]
    fn all_lengths_keep_the_theme_and_random_blocks_do_not_repeat() {
        let mut previous = Vec::new();
        for (theme, topic) in TOPICS.iter().enumerate() {
            for length in [4, 8, 12] {
                for mix in [false, false, true, true] {
                    let deck = build(theme, length, mix, &previous).unwrap();
                    assert!(valid(theme, length, mix, &deck));
                    let fixed = if mix { 0 } else { length.min(8) };
                    assert_eq!(deck[..fixed], topic.cards[..fixed]);
                    assert!(deck[fixed..].iter().all(|id| !previous.contains(id)));
                    previous = deck;
                }
            }
        }
    }

    #[test]
    fn invalid_settings_and_saved_cards_are_rejected() {
        assert!(build(TOPICS.len(), 4, false, &[]).is_err());
        assert!(build(0, usize::MAX, true, &[]).is_err());
        let mut deck = build(0, 4, false, &[]).unwrap();
        assert!(!valid(1, 4, false, &deck));
        assert!(!valid(0, 8, true, &deck));
        deck[0] = "p1".into();
        assert!(!valid(0, 4, true, &deck));
        deck[0] = "p9000".into();
        assert!(!valid(0, 4, true, &deck));
        deck[0] = "p0".into();
        deck[1] = "j0".into();
        assert!(!valid(0, 4, true, &deck));
    }
}
