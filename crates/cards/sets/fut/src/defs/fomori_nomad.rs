use crate::ids::FOMORI_NOMAD;
use mtg_engine_core::card::CardDefinition;

// Fomori Nomad
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FOMORI_NOMAD,
        "Fomori Nomad",
        "{4}{R}",
        &["Nomad", "Giant"],
        4,
        4,
    )
}
