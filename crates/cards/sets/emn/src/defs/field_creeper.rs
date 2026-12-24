use crate::ids::FIELD_CREEPER;
use mtg_engine_core::card::{CardDefinition, CardType::*};

// Field Creeper: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(FIELD_CREEPER, "Field Creeper", "{2}", &["Scarecrow"], 2, 1)
        .also_type(Artifact)
}
