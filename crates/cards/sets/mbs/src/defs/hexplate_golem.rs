use crate::ids::HEXPLATE_GOLEM;
use mtg_engine_core::card::{CardDefinition, CardType};

// Hexplate Golem:
pub fn card() -> CardDefinition {
    CardDefinition::creature(HEXPLATE_GOLEM, "Hexplate Golem", "{7}", &["Golem"], 5, 7)
        .also_type(CardType::Artifact)
}
