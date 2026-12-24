use crate::helpers::*;
use crate::ids::FADE_INTO_ANTIQUITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Fade into Antiquity: Exile target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FADE_INTO_ANTIQUITY, "Fade into Antiquity", "{2}{G}").spell(
        vec![TargetSpec::object(artifact_or_enchantment())],
        Effect::exile(Objects::Target(0)),
    )
}
