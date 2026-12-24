use crate::helpers::*;
use crate::ids::SEISMIC_STRIKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Seismic Strike: Seismic Strike deals damage to target creature equal to the number of Mountains you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SEISMIC_STRIKE, "Seismic Strike", "{2}{R}").spell(
        vec![TargetSpec::creature()],
        // Rule 608.2h: counted as it resolves.
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: count(ObjectFilter::permanent().subtype("Mountain").you_control()),
        },
    )
}
