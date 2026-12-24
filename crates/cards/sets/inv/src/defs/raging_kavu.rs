use crate::ids::RAGING_KAVU;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Raging Kavu: Flash
// Haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAGING_KAVU, "Raging Kavu", "{1}{R}{G}", &["Kavu"], 3, 1)
        .with_keywords(&[Keyword::Flash, Keyword::Haste])
}
