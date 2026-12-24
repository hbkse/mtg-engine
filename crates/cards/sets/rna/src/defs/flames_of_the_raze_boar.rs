use crate::helpers::*;
use crate::ids::FLAMES_OF_THE_RAZE_BOAR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate, TargetSpec};

// Flames of the Raze-Boar: Flames of the Raze-Boar deals 4 damage to target creature an opponent controls. Then Flames of the Raze-Boar deals 2 damage to each other creature that player controls if you control a creature with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLAMES_OF_THE_RAZE_BOAR, "Flames of the Raze-Boar", "{5}{R}").spell(
        vec![TargetSpec::object(opponents_creature())],
        Effect::seq(vec![
            Effect::damage(4, 0),
            Effect::when(
                you_control_one(creatures_you_control().min_power(4)),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(
                        ObjectFilter::creature()
                            .controlled_by(ControllerFilter::TargetPlayerOrController(0))
                            .with(Predicate::Not(Box::new(Predicate::IsTarget(0)))),
                    ),
                    amount: Amount::Fixed(2),
                },
            ),
        ]),
    )
}
