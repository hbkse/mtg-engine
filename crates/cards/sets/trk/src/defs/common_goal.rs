use crate::ids::COMMON_GOAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Common Goal: One or two target creatures you control each deal damage equal to their power to target creature an opponent controls.
pub fn card() -> CardDefinition {
    let your_target = |i| ObjectFilter::creature().with(Predicate::IsTarget(i));
    CardDefinition::sorcery(COMMON_GOAL, "Common Goal", "{1}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::creature().you_control().optional(),
            TargetSpec::creature().opponent_controls(),
        ],
        // Rule 120.4a: both deal their damage at the same time.
        Effect::DealDamage {
            from: Objects::Matching(
                ObjectFilter::creature().any_of(vec![your_target(0), your_target(1)]),
            ),
            to: DamageTo::Target(2),
            amount: Amount::Quantity {
                of: Objects::DamageSource,
                what: Quantity::Power,
            },
        },
    )
}
