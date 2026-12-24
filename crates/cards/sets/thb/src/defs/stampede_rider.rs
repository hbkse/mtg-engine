use crate::helpers::*;
use crate::ids::STAMPEDE_RIDER;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::turn::Step;

// Stampede Rider: Trample
// At the beginning of each combat, if you control a creature with power 4 or greater, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STAMPEDE_RIDER, "Stampede Rider", "{2}{R}", &["Satyr"], 2, 3)
        .with_keywords(&[Trample])
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::BeginningOfCombat, Who::Any),
                you_control_one(creatures_you_control().min_power(4)),
                vec![],
                Effect::pump_self(1, 1),
            )
            .with_text("At the beginning of each combat, if you control a creature with power 4 or greater, this creature gets +1/+1 until end of turn."),
        )
}
