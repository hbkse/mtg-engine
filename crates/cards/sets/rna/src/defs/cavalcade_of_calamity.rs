use crate::helpers::*;
use crate::ids::CAVALCADE_OF_CALAMITY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};

// Cavalcade of Calamity: Whenever a creature you control with power 1 or less attacks, this enchantment deals 1 damage to the player or planeswalker that creature is attacking.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CAVALCADE_OF_CALAMITY, "Cavalcade of Calamity", "{1}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::attacks(creatures_you_control().max_power(1)),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::WhatItAttacks(Objects::Triggering),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("Whenever a creature you control with power 1 or less attacks, this enchantment deals 1 damage to the player or planeswalker that creature is attacking."),
        )
}
