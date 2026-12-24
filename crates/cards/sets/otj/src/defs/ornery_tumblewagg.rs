use crate::helpers::*;
use crate::ids::ORNERY_TUMBLEWAGG;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Ornery Tumblewagg: At the beginning of combat on your turn, put a +1/+1 counter on target creature.
// Whenever this creature attacks while saddled, double the number of +1/+1 counters on target creature.
// Saddle 2 (Tap any number of other creatures you control with total power 2 or more: This Mount becomes saddled until end of turn. Saddle only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORNERY_TUMBLEWAGG,
        "Ornery Tumblewagg",
        "{2}{G}",
        &["Brushwagg", "Mount"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature()],
            plus_counter(0),
        )
        .with_text("At the beginning of combat on your turn, put a +1/+1 counter on target creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self().saddled(true)),
            vec![TargetSpec::creature()],
            Effect::DoubleCounters {
                on: Objects::Target(0),
                counter: Some(CounterKind::PlusOnePlusOne),
            },
        )
        .with_text("Whenever this creature attacks while saddled, double the number of +1/+1 counters on target creature."),
    )
    .with_ability(Ability::saddle(2))
}
