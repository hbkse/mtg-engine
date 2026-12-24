use crate::helpers::*;
use crate::ids::METATHRAN_ELITE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Metathran Elite: This creature can't be blocked as long as it's enchanted.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        METATHRAN_ELITE,
        "Metathran Elite",
        "{1}{U}{U}",
        &["Metathran", "Soldier"],
        2,
        3,
    )
    .with_ability(Ability::as_long_as(
        this_is_enchanted(),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
}
