use crate::helpers::*;
use crate::ids::AGENT_BISHOP_MAN_IN_BLACK;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Agent Bishop, Man in Black: At the beginning of combat on your turn, put a +1/+1 counter on each of up to two target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AGENT_BISHOP_MAN_IN_BLACK,
        "Agent Bishop, Man in Black",
        "{2}{W}",
        &["Human", "Soldier"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![
                TargetSpec::creature().optional(),
                TargetSpec::creature().optional(),
            ],
            Effect::seq(vec![plus_counter(0), plus_counter(1)]),
        )
        .with_text("At the beginning of combat on your turn, put a +1/+1 counter on each of up to two target creatures."),
    )
}
