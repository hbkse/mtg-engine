//! Helpers shared by the client query tests (`queries_*.rs`): cards by
//! name and the client's way of completing an action (auto-paid mana).

use crate::*;
use mtg_engine::queries;
use mtg_engine::*;

/// The implemented card named `name`.
pub fn named(name: &str) -> OracleId {
    mtg_engine::registry::card_named(name)
        .and_then(|c| c.oracle_id)
        .unwrap_or_else(|| panic!("no card {name}"))
}

/// The implemented cards with these names, in order.
pub fn named_all(names: &[&str]) -> Vec<OracleId> {
    names.iter().map(|n| named(n)).collect()
}

/// `name` in P0's hand.
pub fn in_hand(s: &GameState, name: &str) -> ObjectId {
    s.find_in_hand(P0, &named(name))
        .unwrap_or_else(|| panic!("{name} in hand"))
}

/// `name` on P0's battlefield.
pub fn on_battlefield(s: &GameState, name: &str) -> ObjectId {
    s.find_on_battlefield(P0, &named(name))
        .unwrap_or_else(|| panic!("{name} on the battlefield"))
}

/// `queries::can_cast` for `id`, cast normally (or as its Adventure, or a
/// split card's either half).
pub fn can(s: &GameState, id: ObjectId) -> bool {
    queries::can_cast(s, id, false, None)
}

pub fn assert_castable(s: &GameState, name: &str) {
    let id = in_hand(s, name);
    assert!(can(s, id), "{name} should be castable");
}

/// `action` with its mana sources found by `queries::auto_payment`,
/// applied.
pub fn auto_paid(s: &GameState, action: GameAction) -> Result<GameState, String> {
    let paid = queries::auto_payment(s, &action)?;
    apply(s, paid, &ApplyFlags::NONE).map_err(|e| format!("{e:?}"))
}

/// Two of each basic land.
pub fn every_color_of_mana() -> Vec<OracleId> {
    let mut lands = vec![];
    for land in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
        lands.extend(named_all(&[land; 2]));
    }
    lands
}

/// The first activated (non-mana) ability in an `abilities` listing.
pub fn activated(list: &[queries::AbilityInfo]) -> &queries::AbilityInfo {
    list.iter()
        .find(|a| a.kind == queries::AbilityKind::Activated)
        .expect("an activated ability")
}

/// The index of `id`'s ability whose oracle text starts with `text`.
pub fn ability_starting(s: &GameState, id: ObjectId, text: &str) -> usize {
    queries::abilities(s, id, None)
        .iter()
        .find(|a| a.text.as_deref().is_some_and(|t| t.starts_with(text)))
        .map(|a| a.index)
        .unwrap_or_else(|| panic!("no ability {text}"))
}

/// A Battering Craghorn cast face down and resolved, with `lands`
/// Mountains.
pub fn face_down_craghorn(lands: usize) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &named_all(&vec!["Mountain"; lands]))
        .hand(P0, &named_all(&["Battering Craghorn"]))
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let craghorn = in_hand(&s, "Battering Craghorn");
    let s = act(
        &s,
        GameAction::cast(P0, craghorn)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::from_pool()
            })
            .build(),
    );
    let s = resolve_top(&s);
    let face_down = *s.battlefield.last().unwrap();
    assert!(s.object(face_down).unwrap().face_down);
    (s, face_down)
}

/// Checks that `query` gives the same `without_words`: only the words are
/// gone (a text left out, or empty but for symbols and punctuation).
pub fn check_without_words<T: serde::Serialize>(
    what: &str,
    query: impl Fn() -> T,
) -> Result<(), String> {
    use serde_json::Value;
    fn differ(with: &Value, without: &Value, at: &str) -> Option<String> {
        // "{2}{R}" is what a cost is, not a word.
        let word_left = |s: &str| {
            let outside = s.split('{').filter_map(|p| p.split('}').next_back());
            outside.flat_map(str::chars).any(char::is_alphabetic)
        };
        match (with, without) {
            (Value::String(a), Value::String(b)) if a == b || !word_left(b) => None,
            (Value::String(_), Value::Null) => None,
            (Value::Array(a), Value::Array(b)) if a.len() == b.len() => a
                .iter()
                .zip(b)
                .enumerate()
                .find_map(|(i, (a, b))| differ(a, b, &format!("{at}[{i}]"))),
            (Value::Object(a), Value::Object(b)) if b.keys().all(|k| a.contains_key(k)) => {
                a.iter().find_map(|(k, a)| {
                    differ(a, b.get(k).unwrap_or(&Value::Null), &format!("{at}.{k}"))
                })
            }
            (a, b) if a == b => None,
            (a, b) => Some(format!("{at} is {b} without words, {a} with them")),
        }
    }
    let json = |x: T| serde_json::to_value(x).expect("JSON");
    let without = json(queries::without_words(&query));
    differ(&json(query()), &without, what).map_or(Ok(()), Err)
}
