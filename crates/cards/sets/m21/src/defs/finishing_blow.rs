use crate::helpers::*;
use crate::ids::FINISHING_BLOW;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Finishing Blow: Destroy target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FINISHING_BLOW, "Finishing Blow", "{4}{B}").spell(
        vec![TargetSpec::object(creature_or_planeswalker())],
        Effect::Destroy(Objects::Target(0)),
    )
}
