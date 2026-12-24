use crate::ids::SPLENDID_AGONY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Splendid Agony: Distribute two -1/-1 counters among one or two target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPLENDID_AGONY, "Splendid Agony", "{2}{B}").spell(
        vec![TargetSpec::creature().divided_among_at_most(2, 2)],
        Effect::PutCounters {
            on: Objects::EachTarget,
            counter: CounterKind::MinusOneMinusOne,
            count: Amount::Listings,
        },
    )
}
