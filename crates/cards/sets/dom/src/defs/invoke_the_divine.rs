use crate::helpers::*;
use crate::ids::INVOKE_THE_DIVINE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Invoke the Divine: Destroy target artifact or enchantment. You gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INVOKE_THE_DIVINE, "Invoke the Divine", "{2}{W}").spell(
        vec![TargetSpec::object(artifact_or_enchantment())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::gain_life(4),
        ]),
    )
}
