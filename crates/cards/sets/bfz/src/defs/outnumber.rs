use crate::helpers::*;
use crate::ids::OUTNUMBER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Outnumber: Outnumber deals damage to target creature equal to the number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OUTNUMBER, "Outnumber", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: count(creatures_you_control()),
        },
    )
}
