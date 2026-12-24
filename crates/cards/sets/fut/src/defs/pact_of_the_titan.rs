use crate::helpers::*;
use crate::ids::PACT_OF_THE_TITAN;
use crate::token_ids;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;

// Pact of the Titan: Create a 4/4 red Giant creature token.
// At the beginning of your next upkeep, pay {4}{R}. If you don't, you lose the game.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PACT_OF_THE_TITAN, "Pact of the Titan", "{0}")
        // A red color indicator (no mana cost to give it a color).
        .with_color_indicator(&[Color::Red])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("tsr", token_ids::GIANT_4_4_RED), 1),
                Effect::delayed(
                    DelayedAt::NextTime(Box::new(Trigger::your_upkeep())),
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::Mana {
                            mana: cost("{4}{R}"),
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
