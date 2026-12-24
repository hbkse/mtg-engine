use crate::helpers::*;
use crate::ids::PATRON_OF_THE_VALIANT;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;

// Patron of the Valiant: Flying
// When this creature enters, put a +1/+1 counter on each creature you control with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PATRON_OF_THE_VALIANT,
        "Patron of the Valiant",
        "{3}{W}{W}",
        &["Angel"],
        4,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(plus_one_counter_on(Objects::Matching(
            creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
        )))
        .with_text("When this creature enters, put a +1/+1 counter on each creature you control with a +1/+1 counter on it."),
    )
}
