use crate::helpers::*;
use crate::ids::NASTY_LITTLE_RABBIT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::turn::Step;

// Nasty Little Rabbit: Ferocious — At the beginning of combat on your turn, if you control a creature with power 4 or greater, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NASTY_LITTLE_RABBIT,
        "Nasty Little Rabbit",
        "{G}",
        &["Rabbit"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            ferocious(),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Ferocious — At the beginning of combat on your turn, if you control a creature with power 4 or greater, put a +1/+1 counter on this creature."),
    )
}
