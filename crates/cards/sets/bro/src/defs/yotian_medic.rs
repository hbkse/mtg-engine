use crate::ids::YOTIAN_MEDIC;
use mtg_engine_core::ability::Keyword::Lifelink;
use mtg_engine_core::card::CardDefinition;

// Yotian Medic: Lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YOTIAN_MEDIC,
        "Yotian Medic",
        "{2}{W}",
        &["Human", "Cleric", "Soldier"],
        1,
        4,
    )
    .with_keywords(&[Lifelink])
}
