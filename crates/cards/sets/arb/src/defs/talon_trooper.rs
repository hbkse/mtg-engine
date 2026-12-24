use crate::ids::TALON_TROOPER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Talon Trooper: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TALON_TROOPER,
        "Talon Trooper",
        "{1}{W}{U}",
        &["Bird", "Scout"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
}
