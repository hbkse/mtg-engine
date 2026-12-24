use crate::ids::DAYBREAK_CHAPLAIN;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Daybreak Chaplain: Lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAYBREAK_CHAPLAIN,
        "Daybreak Chaplain",
        "{1}{W}",
        &["Human", "Cleric"],
        1,
        3,
    )
    .with_keywords(&[Lifelink])
}
