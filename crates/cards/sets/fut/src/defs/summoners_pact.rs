use crate::helpers::*;
use crate::ids::SUMMONERS_PACT;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Summoner's Pact: Search your library for a green creature card, reveal it, put it into your hand, then shuffle.
// At the beginning of your next upkeep, pay {2}{G}{G}. If you don't, you lose the game.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUMMONERS_PACT, "Summoner's Pact", "{0}")
        // A green color indicator (no mana cost to give it a color).
        .with_color_indicator(&[Color::Green])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::search_library(
                    ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .color(Color::Green),
                    1,
                    CardDestination::Hand,
                ),
                Effect::delayed(
                    DelayedAt::NextTime(Box::new(Trigger::your_upkeep())),
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::Mana {
                            mana: cost("{2}{G}{G}"),
                            life: 0,
                        },
                        then: None,
                        otherwise: Some(Box::new(Effect::LoseGame {
                            player: PlayerRef::Controller,
                        })),
                    },
                ),
            ]),
        )
}
