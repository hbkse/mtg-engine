use crate::helpers::*;
use crate::ids::EXPOSE_TO_DAYLIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Expose to Daylight: Destroy target artifact or enchantment. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EXPOSE_TO_DAYLIGHT, "Expose to Daylight", "{2}{W}").spell(
        vec![TargetSpec::object(artifact_or_enchantment())],
        Effect::seq(vec![Effect::Destroy(Objects::Target(0)), Effect::scry(1)]),
    )
}
