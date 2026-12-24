use crate::helpers::*;
use crate::ids::SCRYING_GLASS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scrying Glass: {3}, {T}: Choose a number greater than 0 and a color. Target opponent reveals their hand. If that opponent reveals exactly the chosen number of cards of the chosen color, you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SCRYING_GLASS, "Scrying Glass", "{2}")
.with_ability(Ability::activated(vec![mana("{3}"), Cost::Tap], vec![TargetSpec::opponent()], Effect::seq(vec![Effect::ChooseNumber { min: 1, max: None }, Effect::ChooseColor, Effect::Reveal(Objects::Matching(ObjectFilter::card_in_hand().controlled_by_target(0))), Effect::when(Condition::AmountEquals { amount: Amount::Minus(Box::new(count(ObjectFilter::card_in_hand().controlled_by_target(0).chosen_color())), Box::new(Amount::ChosenNumber)), n: 0 }, Effect::draw(1))])).with_text("{3}, {T}: Choose a number greater than 0 and a color. Target opponent reveals their hand. If that opponent reveals exactly the chosen number of cards of the chosen color, you draw a card."))
}
