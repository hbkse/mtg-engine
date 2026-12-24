use crate::helpers::*;
use crate::ids::AVATAR_OF_WILL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Avatar of Will: If an opponent has no cards in hand, this spell costs {6} less to cast.
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVATAR_OF_WILL,
        "Avatar of Will",
        "{6}{U}{U}",
        &["Avatar"],
        5,
        6,
    )
    // Two players: "an opponent" is the one opponent.
    .with_ability(Ability::CostsLess {
        amount: 6,
        per: None,
        condition: Some(Condition::Not(Box::new(Condition::AmountAtLeast {
            amount: count(ObjectFilter::card_in_hand().opponent_controls()),
            n: 1,
        }))),
    })
    .with_keywords(&[Keyword::Flying])
}
