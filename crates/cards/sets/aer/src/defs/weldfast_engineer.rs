use crate::ids::WELDFAST_ENGINEER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};
use mtg_engine_core::turn::Step;

// Weldfast Engineer: At the beginning of combat on your turn, target artifact creature you control gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WELDFAST_ENGINEER,
        "Weldfast Engineer",
        "{1}{B}{R}",
        &["Human", "Artificer"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .with(Predicate::Type(vec![CardType::Artifact]))
                    .you_control(),
            )],
            Effect::pump(0, 2, 0),
        )
        .with_text("At the beginning of combat on your turn, target artifact creature you control gets +2/+0 until end of turn."),
    )
}
