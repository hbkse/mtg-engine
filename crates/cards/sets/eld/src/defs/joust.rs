use crate::ids::JOUST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Joust: Choose target creature you control and target creature you don't control. The creature you control gets +2/+1 until end of turn if it's a Knight. Then those creatures fight each other.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(JOUST, "Joust", "{1}{R}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature().you_control()),
            TargetSpec::object(ObjectFilter::creature().opponent_controls()),
        ],
        Effect::seq(vec![
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().subtype("Knight"),
                },
                Effect::pump(0, 2, 1),
            ),
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        ]),
    )
}
