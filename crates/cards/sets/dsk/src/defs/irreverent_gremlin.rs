use crate::helpers::*;
use crate::ids::IRREVERENT_GREMLIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Irreverent Gremlin: Menace (This creature can't be blocked except by two or more creatures.)
// Whenever another creature you control with power 2 or less enters, you may discard a card. If you do, draw a card. Do this only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRREVERENT_GREMLIN,
        "Irreverent Gremlin",
        "{1}{R}",
        &["Gremlin"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        // Rule 603.2h: once it has been done this turn, it doesn't do it again.
        Ability::triggered(
            Trigger::enters(creatures_you_control().other().max_power(2)),
            vec![],
            // "You may discard a card" is the optional discard itself; the
            // action is done (and used up for the turn) only if it happens.
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::DoneOnceThisTurn,
                    Effect::draw(1),
                ]))),
                otherwise: None,
            },
        )
        .do_only_once_each_turn()
        .with_text("Whenever another creature you control with power 2 or less enters, you may discard a card. If you do, draw a card. Do this only once each turn."),
    )
}
