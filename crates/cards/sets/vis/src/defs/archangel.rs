use crate::ids::ARCHANGEL;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Archangel: Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARCHANGEL, "Archangel", "{5}{W}{W}", &["Angel"], 5, 5)
        .with_keywords(&[Flying, Vigilance])
}
