use crate::helpers::*;
use crate::ids::THROW_FROM_THE_SADDLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Throw from the Saddle: Target creature you control gets +1/+1 until end of turn. Put a +1/+1 counter on it instead if it's a Mount. Then it deals damage equal to its power to target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THROW_FROM_THE_SADDLE, "Throw from the Saddle", "{1}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(opponents_creature()),
        ],
        Effect::seq(vec![
            Effect::if_else(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::permanent().subtype("Mount"),
                },
                plus_counter(0),
                Effect::pump(0, 1, 1),
            ),
            deals_its(0, 1, Quantity::Power),
        ]),
    )
}
