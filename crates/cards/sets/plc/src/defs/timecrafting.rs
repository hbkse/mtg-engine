use crate::ids::TIMECRAFTING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Timecrafting: Choose one —
// • Remove X time counters from target permanent or suspended card.
// • Put X time counters on target permanent with a time counter on it or suspended card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TIMECRAFTING, "Timecrafting", "{X}{R}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::in_zone(FilterZone::Any)
                    .any_of(vec![ObjectFilter::permanent(), ObjectFilter::suspended()]),
            )],
            Effect::RemoveCounters {
                from: Objects::Target(0),
                counter: CounterKind::time(),
                count: Amount::X,
            },
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                    ObjectFilter::permanent().with_counter(CounterKind::time()),
                    ObjectFilter::suspended(),
                ]),
            )],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::time(),
                count: Amount::X,
            },
        ),
    ])
}
