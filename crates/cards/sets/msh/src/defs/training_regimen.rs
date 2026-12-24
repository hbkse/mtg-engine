use crate::helpers::*;
use crate::ids::TRAINING_REGIMEN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Training Regimen: Creatures you control with +1/+1 counters on them have trample.
// At the beginning of combat on your turn, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TRAINING_REGIMEN, "Training Regimen", "{3}{G}")
        .with_ability(Ability::grant(
            creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
            Keyword::Trample,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::creature().you_control()],
                plus_one_counter_on(Objects::Target(0)),
            )
            .with_text("At the beginning of combat on your turn, put a +1/+1 counter on target creature you control."),
        )
}
