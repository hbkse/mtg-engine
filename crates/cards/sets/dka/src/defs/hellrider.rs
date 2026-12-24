use crate::helpers::*;
use crate::ids::HELLRIDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};

// Hellrider: Haste
// Whenever a creature you control attacks, this creature deals 1 damage to the player or planeswalker it's attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HELLRIDER, "Hellrider", "{2}{R}{R}", &["Devil"], 3, 3)
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::attacks(creatures_you_control()),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::WhatItAttacks(Objects::Triggering),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("Whenever a creature you control attacks, this creature deals 1 damage to the player or planeswalker it's attacking."),
        )
}
