use crate::helpers::*;
use crate::ids::RELIC_CRUSH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Relic Crush: Destroy target artifact or enchantment and up to one other target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RELIC_CRUSH, "Relic Crush", "{4}{G}").spell(
        // Two places of one instance of "target": they must differ.
        vec![
            TargetSpec::object(artifact_or_enchantment()),
            TargetSpec::object(artifact_or_enchantment()).optional(),
        ],
        Effect::Destroy(Objects::EachTarget),
    )
}
