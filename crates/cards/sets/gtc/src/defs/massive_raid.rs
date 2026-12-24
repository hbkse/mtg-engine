use crate::helpers::*;
use crate::ids::MASSIVE_RAID;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Massive Raid: Massive Raid deals damage to any target equal to the number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MASSIVE_RAID, "Massive Raid", "{1}{R}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: count(creatures_you_control()),
        },
    )
}
