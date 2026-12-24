use crate::helpers::*;
use crate::ids::QUINTORIUS_HISTORY_CHASER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Quintorius, History Chaser: Whenever one or more cards leave your graveyard, create a 3/2 red and white Spirit creature token.
// +1: You may discard a card. If you do, draw two cards, then mill a card.
// −4: Spirits you control gain double strike and vigilance until end of turn.
// Quintorius, History Chaser can be your commander.
pub fn card() -> CardDefinition {
    let spirits = || Objects::Matching(ObjectFilter::permanent().subtype("Spirit").you_control());
    // "Can be your commander" (rule 903.3) is about building a Commander
    // deck: nothing here asks it.
    CardDefinition::planeswalker(
        QUINTORIUS_HISTORY_CHASER,
        "Quintorius, History Chaser",
        "{2}{R}{W}",
        "Quintorius",
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            cards_leave_your_graveyard(),
            vec![],
            Effect::create_tokens(token("soc", token_ids::SPIRIT_3_2_WHITE_RED), 1),
        )
        .with_text("Whenever one or more cards leave your graveyard, create a 3/2 red and white Spirit creature token."),
    )
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::draw(2),
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(1),
                    },
                ]))),
                otherwise: None,
            },
        )
        .with_text("+1: You may discard a card. If you do, draw two cards, then mill a card."),
    )
    .with_ability(
        Ability::loyalty(
            -4,
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(spirits(), Keyword::DoubleStrike),
                Effect::gain_keyword(spirits(), Keyword::Vigilance),
            ]),
        )
        .with_text("−4: Spirits you control gain double strike and vigilance until end of turn."),
    )
}
