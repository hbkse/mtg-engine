use crate::ids::ENCUMBERED_REEJEREY;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Encumbered Reejerey: This creature enters with three -1/-1 counters on it.
// Whenever this creature becomes tapped while it has a -1/-1 counter on it, remove a -1/-1 counter from it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENCUMBERED_REEJEREY,
        "Encumbered Reejerey",
        "{1}{W}",
        &["Merfolk", "Soldier"],
        5,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(3),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            // Rule 603.2: "while" is part of the trigger event, checked as
            // it becomes tapped.
            Trigger::While {
                trigger: Box::new(Trigger::becomes_tapped(ObjectFilter::attached_self())),
                condition: Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::attached_self().with_counter(CounterKind::MinusOneMinusOne),
                },
            },
            vec![],
            Effect::RemoveCounters {
                from: Objects::This,
                counter: CounterKind::MinusOneMinusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever this creature becomes tapped while it has a -1/-1 counter on it, remove a -1/-1 counter from it."),
    )
}
