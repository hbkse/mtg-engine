use crate::ids::GILDED_SENTINEL;
use mtg_engine_core::card::*;

// Gilded Sentinel:
pub fn card() -> CardDefinition {
    CardDefinition::creature(GILDED_SENTINEL, "Gilded Sentinel", "{4}", &["Golem"], 3, 3)
        .also_type(CardType::Artifact)
}
