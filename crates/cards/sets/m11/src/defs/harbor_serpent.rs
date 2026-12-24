use crate::helpers::*;
use crate::ids::HARBOR_SERPENT;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Harbor Serpent: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
// This creature can't attack unless there are five or more Islands on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARBOR_SERPENT,
        "Harbor Serpent",
        "{4}{U}{U}",
        &["Serpent"],
        5,
        5,
    )
    .with_keywords(&[Islandwalk])
    // Rule 508.1c: "can't attack unless ..." is a restriction while the
    // condition doesn't hold.
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(Condition::AmountAtLeast {
            amount: count(ObjectFilter::permanent().subtype("Island")),
            n: 5,
        })),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttack,
        },
    ))
}
