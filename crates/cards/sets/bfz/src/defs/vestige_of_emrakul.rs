use crate::ids::VESTIGE_OF_EMRAKUL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Vestige of Emrakul: Devoid (This card has no color.)
// Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VESTIGE_OF_EMRAKUL,
        "Vestige of Emrakul",
        "{3}{R}",
        &["Eldrazi", "Drone"],
        3,
        4,
    )
    .devoid()
    .with_keywords(&[Keyword::Trample])
}
