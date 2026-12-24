use crate::helpers::*;
use crate::ids::FRIENDLY_RIVALRY;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Friendly Rivalry: Target creature you control and up to one other target legendary creature you control each deal damage equal to their power to target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FRIENDLY_RIVALRY, "Friendly Rivalry", "{R}{G}").spell(
        vec![
            TargetSpec::object(creatures_you_control()),
            TargetSpec::object(
                creatures_you_control()
                    .supertype(Supertype::Legendary)
                    .other_than_target(0),
            )
            .optional(),
            TargetSpec::object(opponents_creature()),
        ],
        // Rule 120.3: each source deals damage equal to its own power, all at
        // once.
        Effect::DealDamage {
            from: Objects::Matching(creatures_you_control().among_targets()),
            to: DamageTo::Target(2),
            amount: Amount::Quantity {
                of: Objects::DamageSource,
                what: Quantity::Power,
            },
        },
    )
}
