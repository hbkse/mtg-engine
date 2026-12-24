//! "Hexproof from [quality]" as a counter (rules 122.1b, 702.11d): a keyword
//! counter can be any variant of hexproof, so a "hexproof from white"
//! counter gives "hexproof from white". The counter is named for the variant
//! (`CounterKind::Named("hexproof from white")`), whose quality is one of
//! `QUALITIES`.
//!
//! What hexproof does is in `engine::targets` (702.11b-h).

use crate::ability::Ability;
use crate::card::CardType;
use crate::mana::Color;
use crate::target::{FilterZone, ObjectFilter, Predicate};

/// The qualities hexproof can be from, each alone: "hexproof from each
/// color" and "from artifacts, creatures, and enchantments" are several
/// hexproof abilities (702.11f-g). (Not "activated and triggered abilities",
/// which isn't a quality of the source and which `Ability::HexproofFrom`
/// can't say.)
pub const QUALITIES: [&str; 15] = [
    "white",
    "blue",
    "black",
    "red",
    "green",
    "monocolored",
    "multicolored",
    "artifacts",
    "battles",
    "creatures",
    "enchantments",
    "instants",
    "lands",
    "planeswalkers",
    "sorceries",
];

/// What a spell or a source of that quality is, on its own.
fn quality(name: &str) -> Option<Predicate> {
    let color = |c| Predicate::Color(vec![c]);
    let card_type = |t| Predicate::Type(vec![t]);
    Some(match name {
        "white" => color(Color::White),
        "blue" => color(Color::Blue),
        "black" => color(Color::Black),
        "red" => color(Color::Red),
        "green" => color(Color::Green),
        // Rule 105.2a: exactly one color.
        "monocolored" => Predicate::ColorCount {
            min: Some(1),
            max: Some(1),
        },
        "multicolored" => Predicate::Multicolored,
        "artifacts" => card_type(CardType::Artifact),
        "battles" => card_type(CardType::Battle),
        "creatures" => card_type(CardType::Creature),
        "enchantments" => card_type(CardType::Enchantment),
        "instants" => card_type(CardType::Instant),
        "lands" => card_type(CardType::Land),
        "planeswalkers" => card_type(CardType::Planeswalker),
        "sorceries" => card_type(CardType::Sorcery),
        _ => return None,
    })
}

/// The name of the counter that gives "hexproof from [quality]".
pub fn counter_name(quality: &str) -> String {
    format!("hexproof from {quality}")
}

/// Rule 122.1b: the variant of hexproof a counter of that name gives.
pub(crate) fn from_counter_name(name: &str) -> Option<Ability> {
    let mut filter = ObjectFilter::in_zone(FilterZone::Any);
    filter
        .all
        .push(quality(name.strip_prefix("hexproof from ")?)?);
    Some(Ability::HexproofFrom(filter))
}

/// Whether hexproof from what matches `filter` is, or includes (702.11f-g),
/// hexproof from the quality `wanted` names.
fn includes(filter: &ObjectFilter, wanted: &Predicate) -> bool {
    let [from] = filter.all.as_slice() else {
        return false;
    };
    match (from, wanted) {
        (Predicate::Color(colors), Predicate::Color(one)) => one.iter().all(|c| colors.contains(c)),
        (Predicate::Type(types), Predicate::Type(one)) => one.iter().all(|t| types.contains(t)),
        (from, wanted) => from == wanted,
    }
}

/// Rule 122.1b: whether one of `abilities` is the keyword a counter of that
/// name gives: hexproof itself for "hexproof", not a variant of it.
pub(crate) fn has_what_counter_gives(abilities: &[Ability], counter: &str) -> bool {
    if let Some(wanted) = counter.strip_prefix("hexproof from ").and_then(quality) {
        return abilities
            .iter()
            .any(|a| matches!(a, Ability::HexproofFrom(from) if includes(from, &wanted)));
    }
    Ability::from_counter_name(counter).is_some_and(|a| abilities.contains(&a))
}
