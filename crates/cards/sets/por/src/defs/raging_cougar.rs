use crate::ids::RAGING_COUGAR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Raging Cougar: Haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAGING_COUGAR, "Raging Cougar", "{2}{R}", &["Cat"], 2, 2)
        .with_keywords(&[Keyword::Haste])
}
