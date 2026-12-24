use crate::helpers::*;
use crate::ids::TRIBUTARY_INSTRUCTOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;

// Tributary Instructor: Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with lesser power.)
// Whenever a creature you control with a +1/+1 counter on it dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRIBUTARY_INSTRUCTOR,
        "Tributary Instructor",
        "{3}{G}",
        &["Merfolk", "Shaman"],
        4,
        4,
    )
    .with_ability(Ability::mentor())
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().with_counter(CounterKind::PlusOnePlusOne)),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a creature you control with a +1/+1 counter on it dies, draw a card."),
    )
}
