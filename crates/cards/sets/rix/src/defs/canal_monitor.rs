use crate::ids::CANAL_MONITOR;
use mtg_engine_core::card::CardDefinition;

// Canal Monitor:
pub fn card() -> CardDefinition {
    CardDefinition::creature(CANAL_MONITOR, "Canal Monitor", "{4}{B}", &["Lizard"], 5, 3)
}
