use crate::helpers::*;
use crate::ids::SHIVAN_SAND_MAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Shivan Sand-Mage: When this creature enters, choose one —
// • Remove two time counters from target permanent or suspended card.
// • Put two time counters on target permanent with a time counter on it or suspended card.
// Suspend 4—{R}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIVAN_SAND_MAGE,
        "Shivan Sand-Mage",
        "{2}{R}{R}",
        &["Lizard", "Shaman"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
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
                        count: Amount::Fixed(2),
                    },
                ),
                (
                    vec![TargetSpec::object(ObjectFilter::in_zone(FilterZone::Any).any_of(
                        vec![
                            ObjectFilter::permanent().with_counter(CounterKind::time()),
                            ObjectFilter::suspended(),
                        ],
                    ))],
                    put_counters(Objects::Target(0), CounterKind::time(), 2),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Remove two time counters from target permanent or suspended card.\n• Put two time counters on target permanent with a time counter on it or suspended card."),
    )
    .suspend(4, "{R}")
}
