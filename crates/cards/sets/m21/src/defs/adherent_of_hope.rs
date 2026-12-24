use crate::helpers::*;
use crate::ids::ADHERENT_OF_HOPE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::turn::Step;

// Adherent of Hope: At the beginning of combat on your turn, if you control a Basri planeswalker, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ADHERENT_OF_HOPE,
        "Adherent of Hope",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            you_control_one(planeswalkers_you_control().subtype("Basri")),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("At the beginning of combat on your turn, if you control a Basri planeswalker, put a +1/+1 counter on this creature."),
    )
}
