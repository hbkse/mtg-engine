use crate::ids::MIDNIGHT_ASSASSIN;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Midnight Assassin: Flying
// Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIDNIGHT_ASSASSIN,
        "Midnight Assassin",
        "{2}{B}",
        &["Vampire", "Assassin"],
        1,
        2,
    )
    .with_keywords(&[Flying, Deathtouch])
}
