use crate::ids::STREETWISE_NEGOTIATOR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Streetwise Negotiator: Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following ability until end of turn.)
// This creature assigns combat damage equal to its toughness rather than its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STREETWISE_NEGOTIATOR,
        "Streetwise Negotiator",
        "{1}{G}",
        &["Cat", "Citizen"],
        0,
        2,
    )
    .with_backup(
        1,
        vec![Ability::Static(
            StaticAbility::AssignCombatDamageByToughness {
                filter: ObjectFilter::attached_self(),
            },
        )],
    )
}
