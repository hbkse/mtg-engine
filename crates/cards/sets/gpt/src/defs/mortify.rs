use crate::ids::MORTIFY;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mortify: Destroy target creature or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MORTIFY, "Mortify", "{1}{W}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().any_type(&[Creature, Enchantment]),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
