use crate::ids::DREAM_PROWLER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Dream Prowler: This creature can't be blocked as long as it's attacking alone.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAM_PROWLER,
        "Dream Prowler",
        "{2}{U}{U}",
        &["Illusion"],
        1,
        5,
    )
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().attacking_alone(),
        },
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
}
