use crate::helpers::*;
use crate::ids::CHRONICLER_OF_HEROES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Chronicler of Heroes: When this creature enters, draw a card if you control a creature with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHRONICLER_OF_HEROES,
        "Chronicler of Heroes",
        "{1}{G}{W}",
        &["Centaur", "Wizard"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::when(
                control_at_least(
                    ObjectFilter::creature().with_counter(CounterKind::PlusOnePlusOne),
                    1,
                ),
                Effect::draw(1),
            ),
        )
        .with_text("When this creature enters, draw a card if you control a creature with a +1/+1 counter on it."),
    )
}
