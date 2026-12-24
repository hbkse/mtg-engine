use crate::helpers::*;
use crate::ids::FATHOM_FLEET_SWORDJACK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};

// Fathom Fleet Swordjack: Whenever this creature attacks, it deals damage to the player or planeswalker it's attacking equal to the number of artifacts you control.
// Encore {5}{R} ({5}{R}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FATHOM_FLEET_SWORDJACK,
        "Fathom Fleet Swordjack",
        "{3}{R}",
        &["Orc", "Pirate"],
        4,
        3,
    )
    .with_ability(
        Ability::when_attacks(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::WhatItAttacks(Objects::This),
            amount: artifacts_you_control(),
        })
        .with_text("Whenever this creature attacks, it deals damage to the player or planeswalker it's attacking equal to the number of artifacts you control."),
    )
    .with_ability(Ability::encore("{5}{R}"))
}
