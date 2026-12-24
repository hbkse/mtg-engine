use crate::helpers::*;
use crate::ids::SANCTUM_OF_STONE_FANGS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Sanctum of Stone Fangs: At the beginning of your first main phase, each opponent loses X life and you gain X life, where X is the number of Shrines you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        SANCTUM_OF_STONE_FANGS,
        "Sanctum of Stone Fangs",
        "{1}{B}",
    )
    .legendary()
    .with_subtypes(&["Shrine"])
    .with_ability(
        // Rule 505.1a: the first main phase is the precombat one.
        Ability::triggered(
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: shrines_you_control(),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: shrines_you_control(),
                },
            ]),
        )
        .with_text("At the beginning of your first main phase, each opponent loses X life and you gain X life, where X is the number of Shrines you control."),
    )
}
