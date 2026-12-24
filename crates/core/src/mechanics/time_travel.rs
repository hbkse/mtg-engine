//! Time travel (keyword action 701.56).
//!
//! Rule 701.56a: "to time travel means to choose any number of permanents you
//! control with one or more time counters on them and/or suspended cards you
//! own in exile with one or more time counters on them and, for each of those
//! objects, put a time counter on it or remove a time counter from it."
//!
//! Asked as two questions (`Effect::ChooseForCounter`): which get a time
//! counter, then which of the others lose one. Only then do the counters
//! change, so nothing is chosen knowing what changed.

use crate::effect::{Amount, Effect, Objects};
use crate::object::CounterKind;
use crate::target::{FilterZone, ObjectFilter};

impl ObjectFilter {
    /// "Suspended card you own [or] permanent you control with a time counter
    /// on it" (rule 701.56a).
    pub fn time_travels() -> ObjectFilter {
        ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
            ObjectFilter::permanent()
                .you_control()
                .with_counter(CounterKind::time()),
            ObjectFilter::suspended().you_own(),
        ])
    }
}

impl Effect {
    /// "Time travel" (rule 701.56a).
    pub fn time_travel() -> Effect {
        let choose = |filter, remove| Effect::ChooseForCounter {
            filter,
            counter: CounterKind::time(),
            remove,
        };
        let (added, removed) = ("time counter added", "time counter removed");
        Effect::seq(vec![
            choose(ObjectFilter::time_travels(), false).named(added),
            choose(
                ObjectFilter::time_travels().other_than(Objects::named(added)),
                true,
            )
            .named(removed),
            Effect::PutCounters {
                on: Objects::named(added),
                counter: CounterKind::time(),
                count: Amount::Fixed(1),
            },
            Effect::RemoveCounters {
                from: Objects::named(removed),
                counter: CounterKind::time(),
                count: Amount::Fixed(1),
            },
        ])
    }
}
