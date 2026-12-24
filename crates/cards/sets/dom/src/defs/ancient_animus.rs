use crate::helpers::*;
use crate::ids::ANCIENT_ANIMUS;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ancient Animus: Put a +1/+1 counter on target creature you control if it's legendary. Then it fights target creature an opponent controls. (Each deals damage equal to its power to the other.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ANCIENT_ANIMUS, "Ancient Animus", "{1}{G}").spell(
        vec![
            TargetSpec::object(creatures_you_control()),
            TargetSpec::object(ObjectFilter::creature().opponent_controls()),
        ],
        Effect::seq(vec![
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().supertype(Supertype::Legendary),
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
