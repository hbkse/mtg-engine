use crate::ids::GIANT_OCTOPUS;
use mtg_engine_core::card::CardDefinition;

// Giant Octopus: vanilla 3/3.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GIANT_OCTOPUS, "Giant Octopus", "{3}{U}", &["Octopus"], 3, 3)
}
