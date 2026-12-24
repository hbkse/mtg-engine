use crate::ids::MUCK_RATS;
use mtg_engine_core::card::CardDefinition;

// Muck Rats: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MUCK_RATS, "Muck Rats", "{B}", &["Rat"], 1, 1)
}
