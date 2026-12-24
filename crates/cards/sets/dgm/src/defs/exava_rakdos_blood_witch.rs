use crate::helpers::*;
use crate::ids::EXAVA_RAKDOS_BLOOD_WITCH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;

// Exava, Rakdos Blood Witch: First strike, haste
// Unleash
// Each other creature you control with a +1/+1 counter on it has haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXAVA_RAKDOS_BLOOD_WITCH,
        "Exava, Rakdos Blood Witch",
        "{2}{B}{R}",
        &["Human", "Cleric"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike, Keyword::Haste])
    .with_ability(Ability::grant(
        creatures_you_control()
            .other()
            .with_counter(CounterKind::PlusOnePlusOne),
        Keyword::Haste,
    ))
    .unleash()
}
