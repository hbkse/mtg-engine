use crate::ids::GLASS_GOLEM;
use mtg_engine_core::card::*;

// Glass Golem:
pub fn card() -> CardDefinition {
    CardDefinition::creature(GLASS_GOLEM, "Glass Golem", "{5}", &["Golem"], 6, 2)
        .also_type(CardType::Artifact)
}
