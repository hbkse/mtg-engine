use crate::ids::SHOWSTOPPING_SURPRISE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Showstopping Surprise: Choose target creature you control. Turn it face up if it's face down. Then it deals damage equal to its power to each other creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHOWSTOPPING_SURPRISE, "Showstopping Surprise", "{3}{R}{R}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            // Rule 708.8: it does nothing to a creature that isn't face down
            // or can't be turned face up.
            Effect::TurnFaceUp(Objects::Target(0)),
            Effect::DealDamage {
                from: Objects::Target(0),
                to: DamageTo::Each(
                    ObjectFilter::creature().with(Predicate::Not(Box::new(Predicate::IsTarget(0)))),
                ),
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
            },
        ]),
    )
}
