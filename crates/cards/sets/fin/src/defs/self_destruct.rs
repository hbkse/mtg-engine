use crate::ids::SELF_DESTRUCT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Self-Destruct: Target creature you control deals X damage to any other target and X damage to itself, where X is its power.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SELF_DESTRUCT, "Self-Destruct", "{1}{R}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::any_other_target(ObjectFilter::permanent().with(Predicate::IsTarget(0))),
        ],
        Effect::DealDamage {
            from: Objects::Target(0),
            to: DamageTo::Several(vec![DamageTo::Target(1), DamageTo::Target(0)]),
            amount: Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::Power,
            },
        },
    )
}
