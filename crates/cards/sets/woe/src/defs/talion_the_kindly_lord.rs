use crate::helpers::*;
use crate::ids::TALION_THE_KINDLY_LORD;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Talion, the Kindly Lord: Flying
// As Talion enters, choose a number between 1 and 10.
// Whenever an opponent casts a spell with mana value, power, or toughness equal to the chosen number, that player loses 2 life and you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TALION_THE_KINDLY_LORD,
        "Talion, the Kindly Lord",
        "{2}{U}{B}",
        &["Faerie", "Noble"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Number { min: 1, max: Some(10) }))
    .with_ability(
        Ability::triggered(
            // Rule 607.5a: with no number chosen it does nothing.
            Trigger::While {
                trigger: Box::new(Trigger::casts(
                Who::Opponent,
                ObjectFilter::spell().any_of(vec![
                    ObjectFilter::spell().mana_value_amount(Amount::ChosenNumber),
                    ObjectFilter::spell().with(Predicate::PowerAmount {
                        min: Some(Box::new(Amount::ChosenNumber)),
                        max: Some(Box::new(Amount::ChosenNumber)),
                    }),
                    ObjectFilter::spell().with(Predicate::ToughnessAmount {
                        min: Some(Box::new(Amount::ChosenNumber)),
                        max: Some(Box::new(Amount::ChosenNumber)),
                    }),
                ]),
            )),
                condition: Condition::NumberChosen,
            },
            vec![],
            Effect::seq(vec![lose(2, PlayerRef::Triggering), Effect::draw(1)]),
        )
        .with_text("Whenever an opponent casts a spell with mana value, power, or toughness equal to the chosen number, that player loses 2 life and you draw a card."),
    )
}
