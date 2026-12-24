use crate::helpers::*;
use crate::ids::SLAUGHTER_PACT;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Slaughter Pact: Destroy target nonblack creature.
// At the beginning of your next upkeep, pay {2}{B}. If you don't, you lose the game.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SLAUGHTER_PACT, "Slaughter Pact", "{0}")
        // A black color indicator (no mana cost to give it a color).
        .with_color_indicator(&[Color::Black])
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().not_color(Color::Black),
            )],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::delayed(
                    DelayedAt::NextTime(Box::new(Trigger::your_upkeep())),
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::Mana {
                            mana: cost("{2}{B}"),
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
