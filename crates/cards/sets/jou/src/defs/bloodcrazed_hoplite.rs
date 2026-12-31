use crate::helpers::*;
use crate::ids::BLOODCRAZED_HOPLITE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bloodcrazed Hoplite: Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on it.
// Whenever a +1/+1 counter is put on this creature, remove a +1/+1 counter from target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODCRAZED_HOPLITE,
        "Bloodcrazed Hoplite",
        "{1}{B}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on it."),
    )
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for each counter put on it.
            Trigger::a_counter_put(
                ObjectFilter::attached_self(),
                CounterKind::PlusOnePlusOne,
                Who::Any,
            ),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::RemoveCounters {
                from: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever a +1/+1 counter is put on this creature, remove a +1/+1 counter from target creature an opponent controls."),
    )
}
