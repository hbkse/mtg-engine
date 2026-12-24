use crate::helpers::*;
use crate::ids::CALL_TO_ARMS;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Call to Arms: As this enchantment enters, choose a color and an opponent.
// White creatures get +1/+1 as long as the chosen color is the most common color among nontoken permanents the chosen player controls but isn't tied for most common.
// When the chosen color isn't the most common color among nontoken permanents the chosen player controls or is tied for most common, sacrifice this enchantment.
pub fn card() -> CardDefinition {
    let of_color = |c: Color| {
        count(
            ObjectFilter::permanent()
                .color(c)
                .token(false)
                .controlled_by(ControllerFilter::ChosenPlayer),
        )
    };
    // Rules 105.1 / 607.2d: more of them than of each other color.
    let most_common = |chosen: Color| {
        let mut all = vec![Condition::ChosenColorIs(chosen)];
        all.extend(
            Color::ALL
                .into_iter()
                .filter(|c| *c != chosen)
                .map(|other| Condition::AmountAtLeast {
                    amount: Amount::Minus(Box::new(of_color(chosen)), Box::new(of_color(other))),
                    n: 1,
                }),
        );
        Condition::All(all)
    };
    let chosen_is_most_common =
        || Condition::Any(Color::ALL.into_iter().map(most_common).collect());
    CardDefinition::enchantment(CALL_TO_ARMS,"Call to Arms","{1}{W}")
.with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
.with_ability(Ability::as_enters_choose(EnterChoiceKind::Opponent))
.with_ability(Ability::as_long_as(chosen_is_most_common(), StaticAbility::ModifyPowerToughness { filter: ObjectFilter::creature().color(Color::White), power: Amount::Fixed(1), toughness: Amount::Fixed(1) }))
.with_ability(
// Rule 603.8: a state trigger.
Ability::triggered(Trigger::State(Condition::Not(Box::new(chosen_is_most_common()))), vec![], Effect::sacrifice(Objects::This)).with_text("When the chosen color isn't the most common color among nontoken permanents the chosen player controls or is tied for most common, sacrifice this enchantment."))
}
