use crate::helpers::*;
use crate::ids::OUTFLANK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Outflank: Outflank deals damage to target attacking or blocking creature equal to the number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OUTFLANK, "Outflank", "{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: count(creatures_you_control()),
        },
    )
}
