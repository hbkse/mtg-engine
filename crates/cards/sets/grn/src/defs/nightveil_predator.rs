use crate::ids::NIGHTVEIL_PREDATOR;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Nightveil Predator: Flying, deathtouch
// Hexproof (This creature can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHTVEIL_PREDATOR,
        "Nightveil Predator",
        "{U}{U}{B}{B}",
        &["Vampire"],
        3,
        3,
    )
    .with_keywords(&[Flying, Deathtouch, Hexproof])
}
