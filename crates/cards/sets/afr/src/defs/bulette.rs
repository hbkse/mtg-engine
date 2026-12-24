use crate::helpers::*;
use crate::ids::BULETTE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::turn::Step;

// Bulette: At the beginning of your end step, if a creature died this turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BULETTE, "Bulette", "{3}{G}", &["Beast"], 3, 3).with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::You),
            Condition::creature_died_this_turn(),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("At the beginning of your end step, if a creature died this turn, put a +1/+1 counter on this creature."),
    )
}
