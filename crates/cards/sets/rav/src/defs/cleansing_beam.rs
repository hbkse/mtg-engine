use crate::helpers::*;
use crate::ids::CLEANSING_BEAM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cleansing Beam: Radiance — Cleansing Beam deals 2 damage to target creature and each other creature that shares a color with it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CLEANSING_BEAM, "Cleansing Beam", "{4}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(radiance(ObjectFilter::creature())),
            amount: Amount::Fixed(2),
        },
    )
}
