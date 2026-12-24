use crate::helpers::*;
use crate::ids::NATURALIZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Naturalize: Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NATURALIZE, "Naturalize", "{1}{G}").spell(
        vec![TargetSpec::object(artifact_or_enchantment())],
        Effect::Destroy(Objects::Target(0)),
    )
}
