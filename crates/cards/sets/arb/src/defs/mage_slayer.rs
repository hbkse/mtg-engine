use crate::ids::MAGE_SLAYER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mage Slayer: Whenever equipped creature attacks, it deals damage equal to its power to the player or planeswalker it's attacking.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(MAGE_SLAYER, "Mage Slayer", "{1}{R}{G}", "{3}").with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![],
            Effect::DealDamage {
                from: Objects::Triggering,
                to: DamageTo::WhatItAttacks(Objects::Triggering),
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("Whenever equipped creature attacks, it deals damage equal to its power to the player or planeswalker it's attacking."),
    )
}
