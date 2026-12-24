use crate::ids::MANED_SERVAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Maned Serval: Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(MANED_SERVAL, "Maned Serval", "{1}{W}", &["Cat"], 1, 4)
        .with_keywords(&[Keyword::Vigilance])
}
