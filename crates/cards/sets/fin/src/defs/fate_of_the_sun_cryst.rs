use crate::helpers::*;
use crate::ids::FATE_OF_THE_SUN_CRYST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fate of the Sun-Cryst: This spell costs {2} less to cast if it targets a tapped creature.
// Destroy target nonland permanent.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FATE_OF_THE_SUN_CRYST, "Fate of the Sun-Cryst", "{4}{W}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::creature().tapped(true),
            }),
        })
        .spell(
            vec![TargetSpec::object(nonland_permanent())],
            Effect::Destroy(Objects::Target(0)),
        )
}
