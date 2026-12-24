use crate::helpers::*;
use crate::ids::STUDY_THE_CLASSICS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Study the Classics: Put a +1/+1 counter on target creature, then double the number of +1/+1 counters on it. You gain life equal to the number of +1/+1 counters on that creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STUDY_THE_CLASSICS, "Study the Classics", "{2}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            plus_counter(0),
            Effect::DoubleCounters {
                on: Objects::Target(0),
                counter: Some(CounterKind::PlusOnePlusOne),
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                },
            },
        ]),
    )
}
