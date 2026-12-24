use crate::ids::HULKING_BUGBEAR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Hulking Bugbear: Haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HULKING_BUGBEAR,
        "Hulking Bugbear",
        "{1}{R}{R}",
        &["Goblin"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Haste])
}
