use crate::helpers::*;
use crate::ids::KNIGHT_OF_THE_WHITE_ORCHID;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Knight of the White Orchid: First strike
// When this creature enters, if an opponent controls more lands than you, you may search your library for a Plains card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    let lands = ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::creature(
        KNIGHT_OF_THE_WHITE_ORCHID,
        "Knight of the White Orchid",
        "{W}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::ForAnyPlayer {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(count(lands.clone().controlled_by_that_player())),
                        Box::new(count(lands.you_control())),
                    ),
                    n: 1,
                }),
            },
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::search_library(ObjectFilter::card_in_library().subtype("Plains"), 1, CardDestination::Battlefield)),
            },
        )
        .with_text("When this creature enters, if an opponent controls more lands than you, you may search your library for a Plains card, put it onto the battlefield, then shuffle."),
    )
}
