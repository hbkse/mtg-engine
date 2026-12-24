use crate::ids::SEIZED_FROM_SLUMBER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Seized from Slumber: This spell costs {3} less to cast if it targets a tapped creature.
// Destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SEIZED_FROM_SLUMBER, "Seized from Slumber", "{4}{W}")
        .with_ability(Ability::CostsLess {
            amount: 3,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::in_zone(FilterZone::Any).tapped(true),
            }),
        })
        .spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
}
