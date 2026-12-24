use crate::helpers::*;
use crate::ids::PLANAR_CLEANSING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Planar Cleansing: Destroy all nonland permanents.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PLANAR_CLEANSING, "Planar Cleansing", "{3}{W}{W}{W}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(nonland_permanent())),
    )
}
