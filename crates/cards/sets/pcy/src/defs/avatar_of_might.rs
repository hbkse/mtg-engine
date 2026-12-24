use crate::helpers::*;
use crate::ids::AVATAR_OF_MIGHT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Avatar of Might: If an opponent controls at least four more creatures than you, this spell costs {6} less to cast.
// Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVATAR_OF_MIGHT,
        "Avatar of Might",
        "{6}{G}{G}",
        &["Avatar"],
        8,
        8,
    )
    // Rule 601.2f: a cost reduction applied as the spell is cast.
    .with_ability(Ability::CostsLess {
        amount: 6,
        per: None,
        condition: Some(Condition::ForAnyPlayer {
            players: PlayerRef::EachOpponent,
            condition: Box::new(Condition::AmountAtLeast {
                amount: Amount::Minus(
                    Box::new(count(ObjectFilter::creature().controlled_by_that_player())),
                    Box::new(count(creatures_you_control())),
                ),
                n: 4,
            }),
        }),
    })
    .with_keywords(&[Keyword::Trample])
}
