use crate::helpers::*;
use crate::ids::INTO_THE_STORY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Into the Story: This spell costs {3} less to cast if an opponent has seven or more cards in their graveyard.
// Draw four cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INTO_THE_STORY, "Into the Story", "{5}{U}{U}")
        .with_ability(Ability::CostsLess {
            amount: 3,
            per: None,
            condition: Some(Condition::ForAnyPlayer {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::AmountAtLeast {
                    amount: count(
                        ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ThatPlayer),
                    ),
                    n: 7,
                }),
            }),
        })
        .spell(vec![], Effect::draw(4))
}
