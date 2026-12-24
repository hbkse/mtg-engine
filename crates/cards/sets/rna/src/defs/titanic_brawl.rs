use crate::helpers::*;
use crate::ids::TITANIC_BRAWL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Titanic Brawl: This spell costs {1} less to cast if it targets a creature you control with a +1/+1 counter on it.
// Target creature you control fights target creature you don't control. (Each deals damage equal to its power to the other.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(TITANIC_BRAWL, "Titanic Brawl", "{1}{G}")
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
            }),
        })
        .spell(
            vec![
                TargetSpec::object(creatures_you_control()),
                TargetSpec::object(opponents_creatures()),
            ],
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        )
}
