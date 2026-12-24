use crate::ids::PALADIN_OF_PREDATION;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Paladin of Predation: Toxic 6 (Players dealt combat damage by this creature also get six poison counters.)
// This creature can't be blocked by creatures with power 2 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PALADIN_OF_PREDATION,
        "Paladin of Predation",
        "{5}{G}{G}",
        &["Phyrexian", "Knight"],
        6,
        7,
    )
    .with_ability(Ability::toxic(6))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
    }))
}
