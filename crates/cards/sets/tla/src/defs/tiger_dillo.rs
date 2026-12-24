use crate::helpers::*;
use crate::ids::TIGER_DILLO;
use mtg_engine_core::ability::{Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Tiger-Dillo: This creature can't attack or block unless you control another creature with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIGER_DILLO,
        "Tiger-Dillo",
        "{1}{R}",
        &["Cat", "Armadillo"],
        4,
        3,
    )
    .with_ability(self_static(
        Condition::Not(Box::new(you_control_one(
            ObjectFilter::creature().you_control().min_power(4).other(),
        ))),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttackOrBlock,
        },
    ))
}
