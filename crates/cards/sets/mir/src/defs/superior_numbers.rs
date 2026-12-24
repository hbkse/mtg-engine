use crate::helpers::*;
use crate::ids::SUPERIOR_NUMBERS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Superior Numbers: Superior Numbers deals damage to target creature equal to the number of creatures you control in excess of the number of creatures target opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SUPERIOR_NUMBERS, "Superior Numbers", "{G}{G}").spell(
        vec![TargetSpec::creature(), TargetSpec::opponent()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::at_least_zero(Amount::Minus(
                Box::new(count(creatures_you_control())),
                Box::new(count(ObjectFilter::creature().controlled_by_target(1))),
            )),
        },
    )
}
