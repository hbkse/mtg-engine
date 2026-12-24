use crate::helpers::*;
use crate::ids::WARDEN_OF_THE_CHAINED;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Warden of the Chained: Trample
// This creature can't attack unless you control another creature with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARDEN_OF_THE_CHAINED,
        "Warden of the Chained",
        "{1}{R}{G}",
        &["Minotaur", "Warrior"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    // Rule 508.1c: "can't attack unless ..." is a restriction while the
    // condition doesn't hold.
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(control_at_least(
            creatures_you_control().other().min_power(4),
            1,
        ))),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttack,
        },
    ))
}
