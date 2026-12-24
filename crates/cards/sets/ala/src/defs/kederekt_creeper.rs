use crate::ids::KEDEREKT_CREEPER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Kederekt Creeper: Menace (This creature can't be blocked except by two or more creatures.)
// Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEDEREKT_CREEPER,
        "Kederekt Creeper",
        "{U}{B}{R}",
        &["Horror"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Menace, Keyword::Deathtouch])
}
