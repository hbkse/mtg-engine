use crate::ids::COLOSSAPEDE;
use mtg_engine_core::card::*;

// Colossapede:
pub fn card() -> CardDefinition {
    CardDefinition::creature(COLOSSAPEDE, "Colossapede", "{4}{G}", &["Insect"], 5, 5)
}
