use crate::helpers::*;
use crate::ids::KEEPER_OF_THE_ACCORD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Keeper of the Accord: At the beginning of each opponent's end step, if that player controls more creatures than you, create a 1/1 white Soldier creature token.
// At the beginning of each opponent's end step, if that player controls more lands than you, you may search your library for a basic Plains card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    // Rule 603.4: an intervening "if", about the player whose end step it is.
    let controls_more = |what: ObjectFilter| Condition::ForAnyPlayer {
        players: PlayerRef::EachOpponent,
        condition: Box::new(Condition::AmountAtLeast {
            amount: Amount::Minus(
                Box::new(count(what.clone().controlled_by_that_player())),
                Box::new(count(what.you_control())),
            ),
            n: 1,
        }),
    };
    CardDefinition::creature(
        KEEPER_OF_THE_ACCORD,
        "Keeper of the Accord",
        "{3}{W}",
        &["Human", "Soldier"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Opponent),
            controls_more(ObjectFilter::creature()),
            vec![],
            Effect::create_tokens(token("cmr", token_ids::SOLDIER_1_1_WHITE), 1),
        )
        .with_text("At the beginning of each opponent's end step, if that player controls more creatures than you, create a 1/1 white Soldier creature token."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Opponent),
            controls_more(ObjectFilter::permanent().with_type(CardType::Land)),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::search_library(
                    ObjectFilter::card_in_library()
                        .supertype(Supertype::Basic)
                        .subtype("Plains"),
                    1,
                    CardDestination::BattlefieldTapped,
                )),
            },
        )
        .with_text("At the beginning of each opponent's end step, if that player controls more lands than you, you may search your library for a basic Plains card, put it onto the battlefield tapped, then shuffle."),
    )
}
