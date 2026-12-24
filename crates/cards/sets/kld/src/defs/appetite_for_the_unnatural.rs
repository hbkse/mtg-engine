use crate::helpers::*;
use crate::ids::APPETITE_FOR_THE_UNNATURAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Appetite for the Unnatural: Destroy target artifact or enchantment. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        APPETITE_FOR_THE_UNNATURAL,
        "Appetite for the Unnatural",
        "{2}{G}",
    )
    .spell(
        vec![TargetSpec::object(artifact_or_enchantment())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::gain_life(2),
        ]),
    )
}
