use crate::ids::RECKLESS_RAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate, TargetSpec};

// Reckless Rage: Reckless Rage deals 4 damage to target creature you don't control and 2 damage to target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RECKLESS_RAGE, "Reckless Rage", "{R}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature().with(Predicate::Not(Box::new(
                Predicate::Controller(ControllerFilter::You),
            )))),
            TargetSpec::object(ObjectFilter::creature().you_control()),
        ],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(4),
            },
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(1),
                amount: Amount::Fixed(2),
            },
        ]),
    )
}
