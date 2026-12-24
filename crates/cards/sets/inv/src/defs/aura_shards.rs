use crate::helpers::*;
use crate::ids::AURA_SHARDS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Aura Shards: Whenever a creature you control enters, you may destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AURA_SHARDS, "Aura Shards", "{1}{G}{W}").with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control()),
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::Optional {
                effect: Box::new(Effect::Destroy(Objects::Target(0))),
            },
        )
        .with_text("Whenever a creature you control enters, you may destroy target artifact or enchantment."),
    )
}
