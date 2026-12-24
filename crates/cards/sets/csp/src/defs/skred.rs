use crate::helpers::*;
use crate::ids::SKRED;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Skred: Skred deals damage to target creature equal to the number of snow permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SKRED, "Skred", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: count(
                ObjectFilter::permanent()
                    .supertype(Supertype::Snow)
                    .you_control(),
            ),
        },
    )
}
