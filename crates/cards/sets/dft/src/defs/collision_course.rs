use crate::helpers::*;
use crate::ids::COLLISION_COURSE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Collision Course: Choose one —
// • Collision Course deals X damage to target creature, where X is the number of permanents you control that are creatures and/or Vehicles.
// • Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COLLISION_COURSE, "Collision Course", "{1}{W}").modal(vec![
        (
            vec![TargetSpec::creature()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(creature_or_vehicle().you_control()),
            },
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
