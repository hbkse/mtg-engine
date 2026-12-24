use crate::helpers::*;
use crate::ids::IVORY_TOWER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Ivory Tower: At the beginning of your upkeep, you gain X life, where X is the number of cards in your hand minus 4.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(IVORY_TOWER, "Ivory Tower", "{1}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            // Rule 107.1b: a negative X gains no life.
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Minus(
                    Box::new(count(ObjectFilter::card_in_hand().you_control())),
                    Box::new(Amount::Fixed(4)),
                ),
            },
        )
        .with_text("At the beginning of your upkeep, you gain X life, where X is the number of cards in your hand minus 4."),
    )
}
