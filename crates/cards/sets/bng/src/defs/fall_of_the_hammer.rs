use crate::ids::FALL_OF_THE_HAMMER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fall of the Hammer: Target creature you control deals damage equal to its power to another target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FALL_OF_THE_HAMMER, "Fall of the Hammer", "{1}{R}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(ObjectFilter::creature().other_than_target(0)),
        ],
        Effect::DealDamage {
            from: Objects::Target(0),
            to: DamageTo::Target(1),
            amount: Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::Power,
            },
        },
    )
}
