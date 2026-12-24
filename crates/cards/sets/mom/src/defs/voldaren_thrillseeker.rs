use crate::helpers::*;
use crate::ids::VOLDAREN_THRILLSEEKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Voldaren Thrillseeker: Backup 2 (When this creature enters, put two +1/+1 counters on target creature. If that's another creature, it gains the following ability until end of turn.)
// {1}, Sacrifice this creature: It deals damage equal to its power to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOLDAREN_THRILLSEEKER,
        "Voldaren Thrillseeker",
        "{2}{R}",
        &["Vampire", "Warrior"],
        1,
        1,
    )
    .with_backup(
        2,
        vec![
            Ability::activated(
                vec![mana("{1}"), Cost::SacrificeThis],
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text(
                "{1}, Sacrifice this creature: It deals damage equal to its power to any target.",
            ),
        ],
    )
}
