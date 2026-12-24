use crate::helpers::*;
use crate::ids::SUNDERING_GROWTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Sundering Growth: Destroy target artifact or enchantment, then populate. (Create a token that's a copy of a creature token you control.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUNDERING_GROWTH, "Sundering Growth", "{G/W}{G/W}").spell(
        vec![TargetSpec::object(artifact_or_enchantment())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::populate(),
        ]),
    )
}
