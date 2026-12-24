use crate::helpers::*;
use crate::ids::TIMEBENDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Timebender: Morph {U}
// When this creature is turned face up, choose one —
// • Remove two time counters from target permanent or suspended card.
// • Put two time counters on target permanent with a time counter on it or suspended card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIMEBENDER,
        "Timebender",
        "{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(Ability::morph("{U}"))
    .with_ability(
        Ability::triggered_modal(
            Trigger::turned_face_up(),
            None,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .any_of(vec![ObjectFilter::permanent(), ObjectFilter::suspended()]),
                    )],
                    Effect::RemoveCounters {
                        from: Objects::Target(0),
                        counter: CounterKind::time(),
                        count: mtg_engine_core::effect::Amount::Fixed(2),
                    },
                ),
                (
                    vec![TargetSpec::object(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                        ObjectFilter::permanent().with_counter(CounterKind::time()),
                        ObjectFilter::suspended(),
                    ]))],
                    put_counters(Objects::Target(0), CounterKind::time(), 2),
                ),
            ],
            false,
        )
        .with_text("When this creature is turned face up, choose one —\n• Remove two time counters from target permanent or suspended card.\n• Put two time counters on target permanent with a time counter on it or suspended card."),
    )
}
