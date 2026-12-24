use crate::ids::STONE_GOLEM;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};

// Stone Golem: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(STONE_GOLEM, "Stone Golem", "{5}", &["Golem"], 4, 4)
        .also_type(Artifact)
}
