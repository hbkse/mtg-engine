use crate::helpers::*;
use crate::ids::AVIZOA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Avizoa: Flying
// {0}: This creature gets +2/+2 until end of turn. You skip your next untap step. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AVIZOA, "Avizoa", "{3}{U}", &["Jellyfish"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated_once_per_turn(
                vec![mana("{0}")],
                vec![],
                Effect::seq(vec![
                    Effect::pump_self(2, 2),
                    Effect::SkipNextStep {
                        player: PlayerRef::Controller,
                        step: Step::Untap,
                    },
                ]),
            )
            .with_text("{0}: This creature gets +2/+2 until end of turn. You skip your next untap step. Activate only once each turn."),
        )
}
