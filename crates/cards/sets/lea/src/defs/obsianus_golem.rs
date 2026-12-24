use crate::ids::OBSIANUS_GOLEM;
use mtg_engine_core::card::{CardDefinition, CardType::*};

// Obsianus Golem: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(OBSIANUS_GOLEM, "Obsianus Golem", "{6}", &["Golem"], 4, 6)
        .also_type(Artifact)
}
