use crate::helpers::*;
use crate::ids::FATE_FORGOTTEN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Fate Forgotten: Exile target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FATE_FORGOTTEN, "Fate Forgotten", "{2}{W}").spell(
        vec![TargetSpec::object(artifact_or_enchantment())],
        Effect::exile(Objects::Target(0)),
    )
}
