use crate::helpers::*;
use crate::ids::DECOMMISSION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Decommission: Destroy target artifact or enchantment.
// Revolt — If a permanent left the battlefield under your control this turn, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DECOMMISSION, "Decommission", "{2}{W}").spell(
        vec![TargetSpec::object(artifact_or_enchantment())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::when(revolt(), Effect::gain_life(3)),
        ]),
    )
}
