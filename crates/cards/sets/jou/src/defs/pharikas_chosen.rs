use crate::ids::PHARIKAS_CHOSEN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Pharika's Chosen: Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PHARIKAS_CHOSEN, "Pharika's Chosen", "{B}", &["Snake"], 1, 1)
        .with_keywords(&[Keyword::Deathtouch])
}
