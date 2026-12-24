use crate::ids::MIST_CLOAKED_HERALD;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Mist-Cloaked Herald: This creature can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIST_CLOAKED_HERALD,
        "Mist-Cloaked Herald",
        "{U}",
        &["Merfolk", "Warrior"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
}
