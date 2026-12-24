use crate::helpers::*;
use crate::ids::CANDLEKEEP_SAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Candlekeep Sage: Commander creatures you own have "When this creature enters or leaves the battlefield, draw a card."
pub fn card() -> CardDefinition {
    background(CANDLEKEEP_SAGE, "Candlekeep Sage", "{2}{U}").with_ability(commander_creatures_have(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_leaves()]),
            vec![],
            Effect::draw(1),
        )
        .with_text("When this creature enters or leaves the battlefield, draw a card."),
    ))
}
