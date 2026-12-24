use crate::ids::SCORCH_SPITTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};

// Scorch Spitter: Whenever this creature attacks, it deals 1 damage to the player or planeswalker it's attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCORCH_SPITTER,
        "Scorch Spitter",
        "{R}",
        &["Elemental", "Lizard"],
        1,
        1,
    )
    .with_ability(
        Ability::when_attacks(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::WhatItAttacks(Objects::This),
            amount: Amount::Fixed(1),
        })
        .with_text("Whenever this creature attacks, it deals 1 damage to the player or planeswalker it's attacking."),
    )
}
