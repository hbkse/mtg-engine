use crate::ids::SERRA_ZEALOT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Serra Zealot: First strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERRA_ZEALOT,
        "Serra Zealot",
        "{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
}
