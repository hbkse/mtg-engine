use crate::helpers::*;
use crate::ids::TAIL_SWIPE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Tail Swipe: Choose target creature you control and target creature you don't control. If you cast this spell during your main phase, the creature you control gets +1/+1 until end of turn. Then those creatures fight each other. (Each deals damage equal to its power to the other.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(TAIL_SWIPE, "Tail Swipe", "{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(opponents_creature()),
        ],
        Effect::seq(vec![
            Effect::when(
                Condition::WhenCast(Box::new(Condition::All(vec![
                    Condition::YourTurn,
                    Condition::Any(vec![
                        Condition::DuringStep(Step::PrecombatMain),
                        Condition::DuringStep(Step::PostcombatMain),
                    ]),
                ]))),
                Effect::pump(0, 1, 1),
            ),
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        ]),
    )
}
