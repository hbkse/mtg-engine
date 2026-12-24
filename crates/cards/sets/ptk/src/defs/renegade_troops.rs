use crate::ids::RENEGADE_TROOPS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Renegade Troops: Haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RENEGADE_TROOPS,
        "Renegade Troops",
        "{4}{R}",
        &["Human", "Soldier"],
        4,
        2,
    )
    .with_keywords(&[Keyword::Haste])
}
