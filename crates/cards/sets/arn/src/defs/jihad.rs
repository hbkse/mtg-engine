use crate::helpers::*;
use crate::ids::JIHAD;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Jihad: As this enchantment enters, choose a color and an opponent.
// White creatures get +2/+1 as long as the chosen player controls a nontoken permanent of the chosen color.
// When the chosen player controls no nontoken permanents of the chosen color, sacrifice this enchantment.
pub fn card() -> CardDefinition {
    let theirs = || {
        one_exists(
            ObjectFilter::permanent()
                .token(false)
                .chosen_color()
                .controlled_by(ControllerFilter::ChosenPlayer),
        )
    };
    CardDefinition::enchantment(JIHAD, "Jihad", "{W}{W}{W}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Opponent))
        .with_ability(Ability::as_long_as(
            theirs(),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::creature().color(Color::White),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(1),
            },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::State(Condition::All(vec![
                    Condition::ColorChosen,
                    Condition::Not(Box::new(theirs())),
                ])),
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text("When the chosen player controls no nontoken permanents of the chosen color, sacrifice this enchantment."),
        )
}
