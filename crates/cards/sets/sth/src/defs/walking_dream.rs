use crate::helpers::*;
use crate::ids::WALKING_DREAM;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Walking Dream: This creature can't be blocked.
// This creature doesn't untap during your untap step if an opponent controls two or more creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALKING_DREAM,
        "Walking Dream",
        "{3}{U}",
        &["Illusion"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: count(opponents_creatures()),
            n: 2,
        },
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::DoesntUntap,
        },
    ))
}
