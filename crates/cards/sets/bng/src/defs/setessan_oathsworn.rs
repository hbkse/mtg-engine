use crate::ids::SETESSAN_OATHSWORN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Setessan Oathsworn: Heroic — Whenever you cast a spell that targets this creature, put two +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SETESSAN_OATHSWORN,
        "Setessan Oathsworn",
        "{1}{G}{G}",
        &["Satyr", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(2),
            },
        )
        .with_text("Heroic — Whenever you cast a spell that targets this creature, put two +1/+1 counters on this creature."),
    )
}
