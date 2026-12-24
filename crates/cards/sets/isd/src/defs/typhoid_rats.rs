use crate::ids::TYPHOID_RATS;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Typhoid Rats: Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(TYPHOID_RATS, "Typhoid Rats", "{B}", &["Rat"], 1, 1)
        .with_keywords(&[Deathtouch])
}
