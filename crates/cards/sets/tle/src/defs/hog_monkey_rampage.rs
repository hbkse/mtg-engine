use crate::helpers::*;
use crate::ids::HOG_MONKEY_RAMPAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hog-Monkey Rampage: Choose target creature you control and target creature an opponent controls. Put a +1/+1 counter on the creature you control if it has power 4 or greater. Then those creatures fight each other. (Each deals damage equal to its power to the other.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(HOG_MONKEY_RAMPAGE, "Hog-Monkey Rampage", "{1}{R/G}").spell(
        vec![
            TargetSpec::object(creatures_you_control()),
            TargetSpec::object(opponents_creature()),
        ],
        Effect::seq(vec![
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().min_power(4),
                },
                plus_one_counter(Objects::Target(0)),
            ),
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        ]),
    )
}
