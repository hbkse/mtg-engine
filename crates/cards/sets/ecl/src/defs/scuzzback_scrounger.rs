use crate::helpers::*;
use crate::ids::SCUZZBACK_SCROUNGER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::turn::Step;

// Scuzzback Scrounger: At the beginning of your first main phase, you may blight 1. If you do, create a Treasure token. (To blight 1, put a -1/-1 counter on a creature you control. A Treasure token is an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCUZZBACK_SCROUNGER,
        "Scuzzback Scrounger",
        "{1}{R}",
        &["Goblin", "Warrior"],
        3,
        2,
    )
    .with_ability(
        // Rule 505.1a: the precombat main phase is the first.
        Ability::triggered(
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            vec![],
            Effect::may_blight(
                1,
                Effect::create_tokens(token("ecl", token_ids::TREASURE), 1),
            ),
        )
        .with_text("At the beginning of your first main phase, you may blight 1. If you do, create a Treasure token."),
    )
}
