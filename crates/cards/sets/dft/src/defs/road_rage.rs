use crate::helpers::*;
use crate::ids::ROAD_RAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Road Rage: Road Rage deals X damage to target creature or planeswalker, where X is 2 plus the number of Mounts and Vehicles you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ROAD_RAGE, "Road Rage", "{R}").spell(
        vec![TargetSpec::object(creature_or_planeswalker())],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::Plus(Box::new(count(mount_or_vehicle().you_control())), 2),
        },
    )
}
