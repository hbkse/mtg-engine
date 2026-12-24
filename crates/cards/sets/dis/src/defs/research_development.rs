use crate::helpers::*;
use crate::ids::RESEARCH_DEVELOPMENT;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Research // Development
// Research ({G}{U}, Instant): Shuffle up to four cards you own from outside the game into your library.
// Development ({3}{U}{R}, Instant): Create a 3/1 red Elemental creature token unless any opponent has you draw a card. Repeat this process two more times.
pub fn card() -> CardDefinition {
    let id = RESEARCH_DEVELOPMENT;
    // Rule 118.12: an opponent may "pay" by having you draw a card; in a
    // two-player game "any opponent" is the opponent.
    let once = || Effect::ForEachPlayer {
        players: PlayerRef::EachOpponent,
        effect: Box::new(Effect::PayOrElse {
            payer: PlayerRef::ThatPlayer,
            cost: ResolutionCost::Perform {
                effect: Box::new(Effect::draw(1)),
                payable: None,
            },
            then: None,
            otherwise: Some(Box::new(Effect::create_tokens(
                token("dis", token_ids::ELEMENTAL_3_1_RED),
                1,
            ))),
        }),
    };
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Research", "{G}{U}").spell(
            vec![],
            // Rule 400.11b: up to four cards, put into the library, which
            // is then shuffled (701.24a).
            Effect::seq(vec![
                Effect::from_outside_game_to_library_top(ObjectFilter::in_zone(FilterZone::Any))
                    .up_to_cards(4),
                Effect::Shuffle {
                    player: PlayerRef::Controller,
                },
            ]),
        ),
        CardDefinition::instant(id, "Development", "{3}{U}{R}")
            .spell(vec![], Effect::seq(vec![once(), once(), once()])),
    )
}
