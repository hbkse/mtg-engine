use crate::ids::AJANIS_SUNSTRIKER;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Ajani's Sunstriker: Lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AJANIS_SUNSTRIKER,
        "Ajani's Sunstriker",
        "{W}{W}",
        &["Cat", "Cleric"],
        2,
        2,
    )
    .with_keywords(&[Lifelink])
}
