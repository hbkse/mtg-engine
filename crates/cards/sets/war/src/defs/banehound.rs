use crate::ids::BANEHOUND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Banehound: Lifelink, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(BANEHOUND, "Banehound", "{B}", &["Nightmare", "Dog"], 1, 1)
        .with_keywords(&[Keyword::Lifelink, Keyword::Haste])
}
