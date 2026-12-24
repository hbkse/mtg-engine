use crate::helpers::*;
use crate::ids::GLACIAL_CRASHER;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Glacial Crasher: Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
// This creature can't attack unless there is a Mountain on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLACIAL_CRASHER,
        "Glacial Crasher",
        "{4}{U}{U}",
        &["Elemental"],
        5,
        5,
    )
    .with_keywords(&[Trample])
    // Rule 508.1c: "can't attack unless ..." is a restriction while the
    // condition doesn't hold.
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(Condition::AmountAtLeast {
            amount: count(ObjectFilter::permanent().subtype("Mountain")),
            n: 1,
        })),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttack,
        },
    ))
}
