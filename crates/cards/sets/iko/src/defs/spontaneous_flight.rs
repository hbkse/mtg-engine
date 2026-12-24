use crate::ids::SPONTANEOUS_FLIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Spontaneous Flight: Target creature gets +2/+2 until end of turn. Put a flying counter on it.
// Rule 122.1b: the flying counter gives it flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPONTANEOUS_FLIGHT, "Spontaneous Flight", "{2}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::Named("flying".into()),
                count: Amount::Fixed(1),
            },
        ]),
    )
}
