use crate::helpers::*;
use crate::ids::IRONWRIGHTS_CLEANSING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ironwright's Cleansing: Exile target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(IRONWRIGHTS_CLEANSING, "Ironwright's Cleansing", "{2}{W}").spell(
        vec![TargetSpec::object(artifact_or_enchantment())],
        Effect::exile(Objects::Target(0)),
    )
}
