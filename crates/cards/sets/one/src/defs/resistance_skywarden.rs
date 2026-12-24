use crate::ids::RESISTANCE_SKYWARDEN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Resistance Skywarden: Reach (This creature can block creatures with flying.)
// Menace (This creature can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RESISTANCE_SKYWARDEN,
        "Resistance Skywarden",
        "{3}{R}{R}",
        &["Ogre", "Rebel"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Reach, Keyword::Menace])
}
