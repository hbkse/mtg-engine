use crate::ids::ZEALOUS_GUARDIAN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Zealous Guardian: Flash
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZEALOUS_GUARDIAN,
        "Zealous Guardian",
        "{W/U}",
        &["Kithkin", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flash])
}
