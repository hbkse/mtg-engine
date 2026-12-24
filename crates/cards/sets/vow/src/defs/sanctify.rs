use crate::helpers::*;
use crate::ids::SANCTIFY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Sanctify: Destroy target artifact or enchantment. You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SANCTIFY, "Sanctify", "{1}{W}").spell(
        vec![TargetSpec::object(artifact_or_enchantment())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::gain_life(3),
        ]),
    )
}
