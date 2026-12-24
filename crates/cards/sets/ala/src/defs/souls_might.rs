use crate::ids::SOULS_MIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Soul's Might: Put X +1/+1 counters on target creature, where X is that creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SOULS_MIGHT, "Soul's Might", "{4}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::Power,
            },
        },
    )
}
