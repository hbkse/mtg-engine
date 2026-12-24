use crate::ids::CHANDRAS_IGNITION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Chandra's Ignition: Target creature you control deals damage equal to its power to each other creature and each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CHANDRAS_IGNITION, "Chandra's Ignition", "{3}{R}{R}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::DealDamage {
            from: Objects::Target(0),
            to: DamageTo::Several(vec![
                DamageTo::Each(
                    ObjectFilter::creature().with(Predicate::Not(Box::new(Predicate::IsTarget(0)))),
                ),
                DamageTo::Players(PlayerRef::EachOpponent),
            ]),
            amount: Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::Power,
            },
        },
    )
}
