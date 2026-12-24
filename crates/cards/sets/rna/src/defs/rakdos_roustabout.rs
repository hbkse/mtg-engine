use crate::ids::RAKDOS_ROUSTABOUT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Rakdos Roustabout: Whenever this creature becomes blocked, it deals 1 damage to the player or planeswalker it's attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAKDOS_ROUSTABOUT,
        "Rakdos Roustabout",
        "{1}{B}{R}",
        &["Ogre", "Warrior"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::WhatItAttacks(Objects::This),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever this creature becomes blocked, it deals 1 damage to the player or planeswalker it's attacking."),
    )
}
