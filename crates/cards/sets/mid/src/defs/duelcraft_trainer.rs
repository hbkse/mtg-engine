use crate::helpers::*;
use crate::ids::DUELCRAFT_TRAINER;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{DoubleStrike, FirstStrike},
    Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Duelcraft Trainer: First strike
// Coven — At the beginning of combat on your turn, if you control three or more creatures with different powers, target creature you control gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUELCRAFT_TRAINER,
        "Duelcraft Trainer",
        "{3}{W}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            coven(),
            vec![TargetSpec::creature().you_control()],
            Effect::gain_keyword(Objects::Target(0), DoubleStrike),
        )
        .with_text("Coven — At the beginning of combat on your turn, if you control three or more creatures with different powers, target creature you control gains double strike until end of turn."),
    )
}
