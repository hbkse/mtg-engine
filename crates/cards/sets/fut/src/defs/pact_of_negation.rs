use crate::helpers::*;
use crate::ids::PACT_OF_NEGATION;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Pact of Negation: Counter target spell.
// At the beginning of your next upkeep, pay {3}{U}{U}. If you don't, you lose the game.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PACT_OF_NEGATION, "Pact of Negation", "{0}")
        // A blue color indicator (no mana cost to give it a color).
        .with_color_indicator(&[Color::Blue])
        .spell(
            vec![TargetSpec::spell()],
            Effect::seq(vec![
                Effect::counter(0),
                Effect::delayed(
                    DelayedAt::NextTime(Box::new(Trigger::your_upkeep())),
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::Mana {
                            mana: cost("{3}{U}{U}"),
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
