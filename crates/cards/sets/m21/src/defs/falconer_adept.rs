use crate::helpers::*;
use crate::ids::FALCONER_ADEPT;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Falconer Adept: Whenever this creature attacks, create a 1/1 white Bird creature token with flying that's tapped and attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FALCONER_ADEPT,
        "Falconer Adept",
        "{3}{W}",
        &["Human", "Soldier"],
        2,
        3,
    )
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("m21", token_ids::BIRD_1_1_WHITE)),
                count: Amount::Fixed(1),
                tapped: true,
                counters: vec![],
                attached_to: None,
            }.named("created"),
            // Rule 508.4: it enters attacking, never "attacked".
            Effect::PutIntoCombatAttacking(Objects::named("created")),
        ]))
        .with_text("Whenever this creature attacks, create a 1/1 white Bird creature token with flying that's tapped and attacking."),
    )
}
