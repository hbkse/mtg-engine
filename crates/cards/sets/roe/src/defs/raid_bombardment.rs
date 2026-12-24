use crate::helpers::*;
use crate::ids::RAID_BOMBARDMENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Raid Bombardment: Whenever a creature you control with power 2 or less attacks, this enchantment deals 1 damage to the player or planeswalker that creature is attacking.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RAID_BOMBARDMENT, "Raid Bombardment", "{2}{R}").with_ability(
        Ability::triggered(
            Trigger::attacks(creatures_you_control().max_power(2)),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::WhatItAttacks(Objects::Triggering),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever a creature you control with power 2 or less attacks, this enchantment deals 1 damage to the player or planeswalker that creature is attacking."),
    )
}
