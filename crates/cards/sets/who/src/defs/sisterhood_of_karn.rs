use crate::ids::SISTERHOOD_OF_KARN;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Sisterhood of Karn: This creature enters with a +1/+1 counter on it.
// Paradox — Whenever you cast a spell from anywhere other than your hand, double the number of +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SISTERHOOD_OF_KARN, "Sisterhood of Karn", "{1}{G}", &["Cleric"], 0, 0)
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().not_cast_from_hand()),
            vec![],
            Effect::DoubleCounters {
                on: Objects::This,
                counter: Some(CounterKind::PlusOnePlusOne),
            },
        )
        .with_text("Paradox — Whenever you cast a spell from anywhere other than your hand, double the number of +1/+1 counters on this creature."),
    )
}
