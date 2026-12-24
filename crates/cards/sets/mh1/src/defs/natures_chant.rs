use crate::helpers::*;
use crate::ids::NATURES_CHANT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nature's Chant: Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NATURES_CHANT, "Nature's Chant", "{1}{G/W}").spell(
        vec![TargetSpec::object(artifact_or_enchantment())],
        Effect::Destroy(Objects::Target(0)),
    )
}
