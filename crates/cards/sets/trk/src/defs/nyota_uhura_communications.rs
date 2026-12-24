use crate::ids::NYOTA_UHURA_COMMUNICATIONS;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Nyota Uhura, Communications: Hailing Frequencies — As Nyota Uhura enters, choose a number between 0 and 10.
// Open a Channel — Whenever an opponent casts a spell with mana value equal to the chosen number, you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NYOTA_UHURA_COMMUNICATIONS,
        "Nyota Uhura, Communications",
        "{2}{U}",
        &["Human", "Officer"],
        2,
        4,
    )
    .legendary()
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Number {
        min: 0,
        max: Some(10),
    }))
    .with_ability(
        Ability::triggered(
            // Rule 607.5a: with no number chosen it does nothing.
            Trigger::While {
                trigger: Box::new(Trigger::casts(
                    Who::Opponent,
                    ObjectFilter::spell().mana_value_amount(Amount::ChosenNumber),
                )),
                condition: Condition::NumberChosen,
            },
            vec![],
            Effect::draw(1),
        )
        .with_text("Open a Channel — Whenever an opponent casts a spell with mana value equal to the chosen number, you draw a card."),
    )
}
