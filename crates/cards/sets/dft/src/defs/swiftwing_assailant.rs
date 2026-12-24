use crate::ids::SWIFTWING_ASSAILANT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Swiftwing Assailant: Flying
// Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// Max speed — This creature gets +0/+1 and has vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SWIFTWING_ASSAILANT,
        "Swiftwing Assailant",
        "{3}{W}",
        &["Bird", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::start_your_engines())
    .with_ability(Ability::max_speed(Ability::anthem(
        ObjectFilter::attached_self(),
        0,
        1,
    )))
    .with_ability(Ability::max_speed(Ability::grant(
        ObjectFilter::attached_self(),
        Keyword::Vigilance,
    )))
}
