use crate::helpers::*;
use crate::ids::COMPY_SWARM;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};

// Compy Swarm: At the beginning of your end step, if a creature died this turn, create a tapped token that's a copy of this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COMPY_SWARM, "Compy Swarm", "{1}{B}{G}", &["Dinosaur"], 2, 2)
        .with_ability(
            // Rule 603.4: an intervening "if" clause.
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::creature_died_this_turn(),
                vec![],
                token_copy(Objects::This, CopyExceptions::default()).tapped(),
            )
            .with_text("At the beginning of your end step, if a creature died this turn, create a tapped token that's a copy of this creature."),
        )
}
