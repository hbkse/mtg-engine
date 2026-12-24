use crate::ids::CARNIVAL_HELLSTEED;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Carnival Hellsteed: First strike, haste
// Unleash
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CARNIVAL_HELLSTEED,
        "Carnival Hellsteed",
        "{4}{B}{R}",
        &["Nightmare", "Horse"],
        5,
        4,
    )
    .with_keywords(&[Keyword::FirstStrike, Keyword::Haste])
    .unleash()
}
