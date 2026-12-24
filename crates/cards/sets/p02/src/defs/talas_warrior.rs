use crate::ids::TALAS_WARRIOR;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Talas Warrior: This creature can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TALAS_WARRIOR,
        "Talas Warrior",
        "{1}{U}{U}",
        &["Human", "Pirate", "Warrior"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
}
