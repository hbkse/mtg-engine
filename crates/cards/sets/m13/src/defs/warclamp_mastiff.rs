use crate::ids::WARCLAMP_MASTIFF;
use mtg_engine_core::ability::Keyword::FirstStrike;
use mtg_engine_core::card::CardDefinition;

// Warclamp Mastiff: First strike (This creature deals combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WARCLAMP_MASTIFF, "Warclamp Mastiff", "{W}", &["Dog"], 1, 1)
        .with_keywords(&[FirstStrike])
}
