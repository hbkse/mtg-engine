use crate::ids::PHANTOM_WARRIOR;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Phantom Warrior: This creature can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHANTOM_WARRIOR,
        "Phantom Warrior",
        "{1}{U}{U}",
        &["Illusion", "Warrior"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
}
