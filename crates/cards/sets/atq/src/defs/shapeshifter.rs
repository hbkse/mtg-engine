use crate::ids::SHAPESHIFTER;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect};

// Shapeshifter: As this creature enters, choose a number between 0 and 7.
// At the beginning of your upkeep, you may choose a number between 0 and 7.
// Shapeshifter's power is equal to the last chosen number and its toughness is equal to 7 minus that number.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHAPESHIFTER, "Shapeshifter", "{6}", &["Shapeshifter"], 0, 7)
        .also_type(CardType::Artifact)
        .star_pt(true, true)
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Number {
            min: 0,
            max: Some(7),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::ChooseNumber {
                        min: 0,
                        max: Some(Amount::Fixed(7)),
                    }),
                },
            )
            .with_text("At the beginning of your upkeep, you may choose a number between 0 and 7."),
        )
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: Amount::ChosenNumber,
                toughness: Amount::Minus(
                    Box::new(Amount::Fixed(7)),
                    Box::new(Amount::ChosenNumber),
                ),
            },
        ))
}
