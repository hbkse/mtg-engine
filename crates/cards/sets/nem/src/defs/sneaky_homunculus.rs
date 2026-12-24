use crate::ids::SNEAKY_HOMUNCULUS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sneaky Homunculus: This creature can't block or be blocked by creatures with power 2 or greater.
pub fn card() -> CardDefinition {
    let big = || ObjectFilter::creature().min_power(2);
    CardDefinition::creature(
        SNEAKY_HOMUNCULUS,
        "Sneaky Homunculus",
        "{1}{U}",
        &["Homunculus", "Illusion"],
        1,
        1,
    )
    // Rules 509.1a / 509.1b.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlockCreatures(big()),
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(big()),
    }))
}
