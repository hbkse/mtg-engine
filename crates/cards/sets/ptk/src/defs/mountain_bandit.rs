use crate::ids::MOUNTAIN_BANDIT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Mountain Bandit: Haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOUNTAIN_BANDIT,
        "Mountain Bandit",
        "{R}",
        &["Human", "Soldier", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Haste])
}
