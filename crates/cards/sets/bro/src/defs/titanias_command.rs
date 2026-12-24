use crate::helpers::*;
use crate::ids::TITANIAS_COMMAND;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Titania's Command: Choose two —
// • Exile target player's graveyard. You gain 1 life for each card exiled this way.
// • Search your library for up to two land cards, put them onto the battlefield tapped, then shuffle.
// • Create two 2/2 green Bear creature tokens.
// • Put two +1/+1 counters on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TITANIAS_COMMAND, "Titania's Command", "{4}{G}{G}").modal_choose(
        2,
        false,
        vec![
            (
                vec![TargetSpec::player()],
                Effect::seq(vec![
                    Effect::exile(Objects::Matching(
                        ObjectFilter::card_in_graveyard().controlled_by_target(0),
                    ))
                    .named("exiled"),
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::named("exiled"),
                    },
                ]),
            ),
            (
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library().with_type(CardType::Land),
                    2,
                    CardDestination::BattlefieldTapped,
                ),
            ),
            (
                vec![],
                Effect::create_tokens(token("bro", token_ids::BEAR_2_2_GREEN), 2),
            ),
            (
                vec![],
                plus_one(Objects::Matching(creatures_you_control()), 2),
            ),
        ],
    )
}
