use crate::ids::BARBARY_APES;
use mtg_engine_core::card::CardDefinition;

// Barbary Apes
pub fn card() -> CardDefinition {
    CardDefinition::creature(BARBARY_APES, "Barbary Apes", "{1}{G}", &["Ape"], 2, 2)
}
