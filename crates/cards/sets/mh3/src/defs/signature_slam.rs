use crate::helpers::*;
use crate::ids::SIGNATURE_SLAM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Signature Slam: Put a +1/+1 counter on target creature you control, then each modified creature you control deals damage equal to its power to target creature you don't control. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SIGNATURE_SLAM, "Signature Slam", "{2}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::creature().opponent_controls(),
        ],
        Effect::seq(vec![
            plus_one_counter_on(Objects::Target(0)),
            // Rule 608.2c: "modified" is judged after the counter is put.
            Effect::DealDamage {
                from: Objects::Matching(creatures_you_control().modified(true)),
                to: DamageTo::Target(1),
                amount: Amount::Quantity {
                    of: Objects::DamageSource,
                    what: Quantity::Power,
                },
            },
        ]),
    )
}
