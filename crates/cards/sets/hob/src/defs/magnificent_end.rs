use crate::ids::MAGNIFICENT_END;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Magnificent End: This spell costs {3} less to cast if it targets a tapped creature.
// Magnificent End deals 5 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MAGNIFICENT_END, "Magnificent End", "{4}{W}")
        .with_ability(Ability::CostsLess {
            amount: 3,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::in_zone(FilterZone::Any).tapped(true),
            }),
        })
        .spell(vec![TargetSpec::creature()], Effect::damage(5, 0))
}
