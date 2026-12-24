use crate::helpers::*;
use crate::ids::MARAUDING_MAULHORN;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Marauding Maulhorn: This creature attacks each combat if able unless you control a creature named Advocate of the Beast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARAUDING_MAULHORN,
        "Marauding Maulhorn",
        "{2}{R}{R}",
        &["Beast"],
        5,
        3,
    )
    // Rule 508.1d: a requirement on attacking while the condition holds.
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(you_control_one(
            creatures_you_control().named("Advocate of the Beast"),
        ))),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::AttacksEachCombatIfAble,
        },
    ))
}
