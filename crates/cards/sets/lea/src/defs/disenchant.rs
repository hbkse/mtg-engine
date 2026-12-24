use crate::ids::DISENCHANT;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Disenchant: Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISENCHANT, "Disenchant", "{1}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().any_type(&[Artifact, Enchantment]),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
