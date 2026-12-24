use crate::helpers::*;
use crate::ids::ZIMONE_PARADOX_SCULPTOR;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Zimone, Paradox Sculptor: At the beginning of combat on your turn, put a +1/+1 counter on each of up to two target creatures you control. {G}{U}, {T}: Double the number of each kind of counter on up to two target creatures and/or artifacts you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZIMONE_PARADOX_SCULPTOR,
        "Zimone, Paradox Sculptor",
        "{2}{G}{U}",
        &["Human", "Wizard"],
        1,
        4,
    )
    .legendary()
    .with_ability(Ability::triggered(
        Trigger::step_begins(Step::BeginningOfCombat, Who::You),
        vec![
            TargetSpec::creature().you_control().optional(),
            TargetSpec::creature().you_control().optional(),
        ],
        Effect::seq(vec![plus_counter(0), plus_counter(1)]),
    ).with_text("At the beginning of combat on your turn, put a +1/+1 counter on each of up to two target creatures you control."))
    .with_ability(Ability::activated(
        vec![mana("{G}{U}"), Cost::Tap],
        vec![
            TargetSpec::object(
                ObjectFilter::permanent()
                    .any_type(&[Creature, Artifact])
                    .you_control(),
            )
            .optional(),
            TargetSpec::object(
                ObjectFilter::permanent()
                    .any_type(&[Creature, Artifact])
                    .you_control(),
            )
            .optional(),
        ],
        Effect::seq(vec![
            Effect::DoubleCounters {
                on: Objects::Target(0),
                counter: None,
            },
            Effect::DoubleCounters {
                on: Objects::Target(1),
                counter: None,
            },
        ]),
    ).with_text("{G}{U}, {T}: Double the number of each kind of counter on up to two target creatures and/or artifacts you control."))
}
