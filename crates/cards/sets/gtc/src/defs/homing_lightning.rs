use crate::helpers::*;
use crate::ids::HOMING_LIGHTNING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Homing Lightning: Homing Lightning deals 4 damage to target creature and each other creature with the same name as that creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HOMING_LIGHTNING, "Homing Lightning", "{2}{R}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(target_or_namesake(ObjectFilter::creature())),
            amount: Amount::Fixed(4),
        },
    )
}
