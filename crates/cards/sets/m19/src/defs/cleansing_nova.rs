use crate::helpers::*;
use crate::ids::CLEANSING_NOVA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cleansing Nova: Choose one —
// • Destroy all creatures.
// • Destroy all artifacts and enchantments.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CLEANSING_NOVA, "Cleansing Nova", "{3}{W}{W}").modal(vec![
        (
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
        ),
        (
            vec![],
            Effect::Destroy(Objects::Matching(artifact_or_enchantment())),
        ),
    ])
}
