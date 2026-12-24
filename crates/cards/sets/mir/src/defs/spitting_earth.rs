use crate::helpers::*;
use crate::ids::SPITTING_EARTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spitting Earth: Spitting Earth deals damage to target creature equal to the number of Mountains you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPITTING_EARTH, "Spitting Earth", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: count(ObjectFilter::permanent().subtype("Mountain").you_control()),
        },
    )
}
