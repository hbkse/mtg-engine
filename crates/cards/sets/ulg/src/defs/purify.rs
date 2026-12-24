use crate::helpers::*;
use crate::ids::PURIFY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Purify: Destroy all artifacts and enchantments.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PURIFY, "Purify", "{3}{W}{W}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(artifact_or_enchantment())),
    )
}
