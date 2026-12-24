use crate::helpers::*;
use crate::ids::ELVEN_RITE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Elven Rite: Distribute two +1/+1 counters among one or two target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ELVEN_RITE, "Elven Rite", "{1}{G}").spell(
        vec![TargetSpec::creature().divided_among_at_most(2, 2)],
        Effect::PutCounters {
            on: Objects::EachTarget,
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Listings,
        },
    )
}
