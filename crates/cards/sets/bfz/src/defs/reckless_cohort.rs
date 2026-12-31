use crate::helpers::*;
use crate::ids::RECKLESS_COHORT;
use mtg_engine_core::ability::{Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Reckless Cohort: This creature attacks each combat if able unless you control another Ally.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RECKLESS_COHORT,
        "Reckless Cohort",
        "{1}{R}",
        &["Human", "Warrior", "Ally"],
        2,
        2,
    )
    .with_ability(mtg_engine_core::ability::Ability::as_long_as(
        Condition::Not(Box::new(control_at_least(
            ObjectFilter::permanent().subtype("Ally").other(),
            1,
        ))),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::AttacksEachCombatIfAble,
        },
    ))
}
