use crate::ids::DURKWOOD_BOARS;
use mtg_engine_core::card::CardDefinition;

// Durkwood Boars: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DURKWOOD_BOARS, "Durkwood Boars", "{4}{G}", &["Boar"], 4, 4)
}
