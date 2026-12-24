use crate::ids::LACCOLITH_RIG;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Laccolith Rig: Enchant creature
// Whenever enchanted creature becomes blocked, you may have it deal damage equal to its power to target creature. If you do, the first creature assigns no combat damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        LACCOLITH_RIG,
        "Laccolith Rig",
        "{R}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached(),
                each_creature: false,
                by: None,
            },
            vec![TargetSpec::creature()],
            // "It" is the creature that became blocked, riding after the
            // target: the Rig may have moved since (ruling).
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::DealDamage {
                        from: Objects::Triggering,
                        to: DamageTo::Target(0),
                        amount: Amount::Quantity {
                            of: Objects::Triggering,
                            what: Quantity::Power,
                        },
                    },
                    // Rule 510.1a.
                    Effect::restrict(Objects::Triggering, Restriction::AssignsNoCombatDamage),
                ])),
            },
        )
        .with_text("Whenever enchanted creature becomes blocked, you may have it deal damage equal to its power to target creature. If you do, the first creature assigns no combat damage this turn."),
    )
}
