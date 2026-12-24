use crate::helpers::*;
use crate::ids::STRENGTH_OF_THE_PACK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Strength of the Pack: Put two +1/+1 counters on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STRENGTH_OF_THE_PACK, "Strength of the Pack", "{4}{G}{G}").spell(
        vec![],
        Effect::PutCounters {
            on: Objects::Matching(creatures_you_control()),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(2),
        },
    )
}
