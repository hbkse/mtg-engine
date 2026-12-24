use crate::ids::STANDING_TROOPS;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::CardDefinition;

// Standing Troops: Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STANDING_TROOPS,
        "Standing Troops",
        "{2}{W}",
        &["Human", "Soldier"],
        1,
        4,
    )
    .with_keywords(&[Vigilance])
}
