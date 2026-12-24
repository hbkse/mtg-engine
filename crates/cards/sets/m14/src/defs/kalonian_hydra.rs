use crate::helpers::*;
use crate::ids::KALONIAN_HYDRA;
use mtg_engine_core::ability::{Ability, Keyword::Trample, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Kalonian Hydra: Trample
// This creature enters with four +1/+1 counters on it.
// Whenever this creature attacks, double the number of +1/+1 counters on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KALONIAN_HYDRA,
        "Kalonian Hydra",
        "{3}{G}{G}",
        &["Hydra"],
        0,
        0,
    )
    .with_keywords(&[Trample])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(4),
        condition: None,
    }))
    .with_ability(
        Ability::when_attacks(Effect::DoubleCounters {
            on: Objects::Matching(creatures_you_control()),
            counter: Some(CounterKind::PlusOnePlusOne),
        })
        .with_text("Whenever this creature attacks, double the number of +1/+1 counters on each creature you control."),
    )
}
