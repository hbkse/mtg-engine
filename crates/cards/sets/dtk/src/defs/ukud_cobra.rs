use crate::ids::UKUD_COBRA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Ukud Cobra: Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(UKUD_COBRA, "Ukud Cobra", "{3}{B}", &["Snake"], 2, 5)
        .with_keywords(&[Keyword::Deathtouch])
}
