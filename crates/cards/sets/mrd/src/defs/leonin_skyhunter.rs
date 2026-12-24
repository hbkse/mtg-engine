use crate::ids::LEONIN_SKYHUNTER;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Leonin Skyhunter: Flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEONIN_SKYHUNTER,
        "Leonin Skyhunter",
        "{W}{W}",
        &["Cat", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Flying])
}
