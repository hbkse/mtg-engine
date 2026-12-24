use crate::ids::AVEN_SKIRMISHER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Aven Skirmisher: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_SKIRMISHER,
        "Aven Skirmisher",
        "{W}",
        &["Bird", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
}
