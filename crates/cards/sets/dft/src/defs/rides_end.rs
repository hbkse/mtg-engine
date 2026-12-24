use crate::helpers::*;
use crate::ids::RIDES_END;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Ride's End: This spell costs {3} less to cast if it targets a tapped permanent.
// Exile target creature or Vehicle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RIDES_END, "Ride's End", "{4}{W}")
        .with_ability(Ability::CostsLess {
            amount: 3,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::in_zone(FilterZone::Any).tapped(true),
            }),
        })
        .spell(
            vec![TargetSpec::object(creature_or_vehicle())],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: false,
            },
        )
}
