use crate::helpers::*;
use crate::ids::SKYKNIGHT_VANGUARD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Skyknight Vanguard: Flying
// Whenever this creature attacks, create a 1/1 white Soldier creature token that's tapped and attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYKNIGHT_VANGUARD,
        "Skyknight Vanguard",
        "{R}{W}",
        &["Human", "Knight"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("m20", token_ids::SOLDIER_1_1_WHITE)),
                count: 1.into(),
                tapped: true,
                counters: vec![],
                attached_to: None,
            }.named("created"),
            // Rule 508.4: it enters attacking.
            Effect::PutIntoCombatAttacking(Objects::named("created")),
        ]))
        .with_text("Whenever this creature attacks, create a 1/1 white Soldier creature token that's tapped and attacking."),
    )
}
