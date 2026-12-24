use crate::ids::LINEBREAKER_BALOTH;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Linebreaker Baloth: Enlist (As this creature attacks, you may tap a nonattacking creature you control without summoning sickness. When you do, add its power to this creature's until end of turn.)
// This creature can't be blocked by creatures with power 2 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LINEBREAKER_BALOTH,
        "Linebreaker Baloth",
        "{3}{G}{G}",
        &["Beast"],
        4,
        5,
    )
    .with_ability(Ability::enlist())
    // Rule 509.1b: a restriction on blocking it.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
    }))
}
