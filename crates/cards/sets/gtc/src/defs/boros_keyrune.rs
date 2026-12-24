use crate::helpers::*;
use crate::ids::BOROS_KEYRUNE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Boros Keyrune: {T}: Add {R} or {W}.
// {R}{W}: This artifact becomes a 1/1 red and white Soldier artifact creature with double strike until end of turn. (It deals both first-strike and regular combat damage.)
pub fn card() -> CardDefinition {
    keyrune(
        BOROS_KEYRUNE,
        "Boros Keyrune",
        [Red, White],
        "{R}{W}",
        ("Soldier", 1, 1),
        vec![Ability::Keyword(Keyword::DoubleStrike)],
        vec![],
        "{R}{W}: This artifact becomes a 1/1 red and white Soldier artifact creature with double strike until end of turn. (It deals both first-strike and regular combat damage.)",
    )
}
