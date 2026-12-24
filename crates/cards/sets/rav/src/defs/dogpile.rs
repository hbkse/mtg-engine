use crate::helpers::*;
use crate::ids::DOGPILE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dogpile: Dogpile deals damage to any target equal to the number of attacking creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DOGPILE, "Dogpile", "{3}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: count(ObjectFilter::creature().you_control().attacking()),
        },
    )
}
