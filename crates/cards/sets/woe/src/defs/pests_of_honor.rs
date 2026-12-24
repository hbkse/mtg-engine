use crate::helpers::*;
use crate::ids::PESTS_OF_HONOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::turn::Step;

// Pests of Honor: Celebration — At the beginning of combat on your turn, if two or more nonland permanents entered the battlefield under your control this turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PESTS_OF_HONOR, "Pests of Honor", "{2}{W}", &["Mouse"], 2, 2)
        .with_ability(
            // Rule 603.4: an intervening "if" clause.
            Ability::triggered_if(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                celebration(),
                vec![],
                plus_one(Objects::This, 1),
            )
            .with_text("Celebration — At the beginning of combat on your turn, if two or more nonland permanents entered the battlefield under your control this turn, put a +1/+1 counter on this creature."),
        )
}
