use crate::helpers::*;
use crate::ids::BUSHMASTER_COILED_HENCHMAN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;

// Bushmaster, Coiled Henchman: Deathtouch
// Each other creature you control with a +1/+1 counter on it has deathtouch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BUSHMASTER_COILED_HENCHMAN,
        "Bushmaster, Coiled Henchman",
        "{1}{G}",
        &["Snake", "Human", "Villain"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::grant(
        creatures_you_control()
            .other()
            .with_counter(CounterKind::PlusOnePlusOne),
        Keyword::Deathtouch,
    ))
}
