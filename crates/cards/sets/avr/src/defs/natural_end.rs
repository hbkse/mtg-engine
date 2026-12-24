use crate::helpers::*;
use crate::ids::NATURAL_END;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Natural End: Destroy target artifact or enchantment. You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NATURAL_END, "Natural End", "{2}{G}").spell(
        vec![TargetSpec::object(artifact_or_enchantment())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::gain_life(3),
        ]),
    )
}
