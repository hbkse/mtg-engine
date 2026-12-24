use crate::helpers::*;
use crate::ids::SILVERQUILL_CHARM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Silverquill Charm: Choose one —
// • Put two +1/+1 counters on target creature.
// • Exile target creature with power 2 or less.
// • Each opponent loses 3 life and you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SILVERQUILL_CHARM, "Silverquill Charm", "{W}{B}").modal(vec![
        (
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(2),
            },
        ),
        (
            vec![TargetSpec::object(ObjectFilter::creature().max_power(2))],
            Effect::exile(Objects::Target(0)),
        ),
        (vec![], drain(3)),
    ])
}
