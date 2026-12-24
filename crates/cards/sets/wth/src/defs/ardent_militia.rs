use crate::ids::ARDENT_MILITIA;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Ardent Militia: Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARDENT_MILITIA,
        "Ardent Militia",
        "{4}{W}",
        &["Human", "Soldier"],
        2,
        5,
    )
    .with_keywords(&[Vigilance])
}
