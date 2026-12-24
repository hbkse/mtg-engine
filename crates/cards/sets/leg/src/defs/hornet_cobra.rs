use crate::ids::HORNET_COBRA;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Hornet Cobra: First strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(HORNET_COBRA, "Hornet Cobra", "{1}{G}{G}", &["Snake"], 2, 1)
        .with_keywords(&[Keyword::FirstStrike])
}
