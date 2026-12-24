use crate::ids::SPLATTER_THUG;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Splatter Thug: First strike
// Unleash
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPLATTER_THUG,
        "Splatter Thug",
        "{2}{R}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .unleash()
}
