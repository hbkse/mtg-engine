use crate::ids::DUST_OF_MOMENTS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Dust of Moments: Choose one —
// • Remove two time counters from each permanent and each suspended card.
// • Put two time counters on each permanent with a time counter on it and each suspended card.
pub fn card() -> CardDefinition {
    let with_time = || {
        ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
            ObjectFilter::permanent().with_counter(CounterKind::time()),
            ObjectFilter::suspended(),
        ])
    };
    CardDefinition::instant(DUST_OF_MOMENTS, "Dust of Moments", "{2}{W}").modal(vec![
        (
            vec![],
            Effect::RemoveCounters {
                from: Objects::Matching(with_time()),
                counter: CounterKind::time(),
                count: Amount::Fixed(2),
            },
        ),
        (
            vec![],
            Effect::PutCounters {
                on: Objects::Matching(with_time()),
                counter: CounterKind::time(),
                count: Amount::Fixed(2),
            },
        ),
    ])
}
