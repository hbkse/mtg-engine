use crate::helpers::*;
use crate::ids::BARGAINING_TABLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Bargaining Table: {X}, {T}: Draw a card. X is the number of cards in an opponent's hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BARGAINING_TABLE, "Bargaining Table", "{5}").with_ability(
        Ability::activated(vec![mana("{X}"), Cost::Tap], vec![], Effect::draw(1))
            // Rule 107.3c; two players: the opponent chosen is the only one.
            .with_x_is(count(
                ObjectFilter::card_in_hand().controlled_by(ControllerFilter::Opponent),
            ))
            .with_text("{X}, {T}: Draw a card. X is the number of cards in an opponent's hand."),
    )
}
