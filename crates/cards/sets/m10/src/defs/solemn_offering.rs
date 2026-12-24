use crate::helpers::*;
use crate::ids::SOLEMN_OFFERING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Solemn Offering: Destroy target artifact or enchantment. You gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SOLEMN_OFFERING, "Solemn Offering", "{2}{W}").spell(
        vec![TargetSpec::object(artifact_or_enchantment())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::gain_life(4),
        ]),
    )
}
