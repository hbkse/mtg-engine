use crate::helpers::*;
use crate::ids::ULTIMATE_ALLIANCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ultimate Alliance: Ultimate Alliance deals damage equal to the number of creatures you control to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ULTIMATE_ALLIANCE, "Ultimate Alliance", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: count(creatures_you_control()),
        },
    )
}
