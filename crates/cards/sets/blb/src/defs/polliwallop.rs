use crate::helpers::*;
use crate::ids::POLLIWALLOP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Polliwallop: Affinity for Frogs (This spell costs {1} less to cast for each Frog you control.)
// Target creature you control deals damage equal to twice its power to target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(POLLIWALLOP, "Polliwallop", "{3}{G}")
        .with_ability(Ability::Affinity(
            ObjectFilter::permanent().subtype("Frog").you_control(),
        ))
        .spell(
            vec![
                TargetSpec::object(creatures_you_control()),
                TargetSpec::object(opponents_creature()),
            ],
            Effect::DealDamage {
                from: Objects::Target(0),
                to: DamageTo::Target(1),
                amount: Amount::Scaled(
                    Box::new(Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Power,
                    }),
                    2,
                ),
            },
        )
}
