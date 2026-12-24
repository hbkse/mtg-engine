use crate::ids::BRONZE_SABLE;
use mtg_engine_core::card::{CardDefinition, CardType::*};

// Bronze Sable: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRONZE_SABLE, "Bronze Sable", "{2}", &["Sable"], 2, 1)
        .also_type(Artifact)
}
