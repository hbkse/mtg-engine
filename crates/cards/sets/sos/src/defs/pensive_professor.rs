use crate::ids::PENSIVE_PROFESSOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Pensive Professor: Increment (Whenever you cast a spell, if the amount of mana you spent is greater than this creature's power or toughness, put a +1/+1 counter on this creature.)
// Whenever one or more +1/+1 counters are put on this creature, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PENSIVE_PROFESSOR,
        "Pensive Professor",
        "{1}{U}{U}",
        &["Human", "Wizard"],
        0,
        2,
    )
    .with_ability(Ability::increment())
    .with_ability(
        Ability::triggered(
            Trigger::counters_put(
                ObjectFilter::attached_self(),
                CounterKind::PlusOnePlusOne,
                Who::Any,
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever one or more +1/+1 counters are put on this creature, draw a card."),
    )
}
