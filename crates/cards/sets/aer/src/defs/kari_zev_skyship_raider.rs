use crate::helpers::*;
use crate::ids::KARI_ZEV_SKYSHIP_RAIDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;

// Kari Zev, Skyship Raider: First strike, menace. Whenever Kari Zev attacks, create Ragavan, a legendary 2/1 red Monkey creature token. Ragavan enters tapped and attacking. Exile that token at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KARI_ZEV_SKYSHIP_RAIDER,
        "Kari Zev, Skyship Raider",
        "{1}{R}",
        &["Human", "Pirate"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[FirstStrike, Menace])
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::CreateTokens {
                player: mtg_engine_core::effect::PlayerRef::Controller,
                token: Box::new(
                    token("aer", token_ids::RAGAVAN),
                ),
                count: 1.into(),
                tapped: true,
                counters: vec![],
                attached_to: None,
            }.named("created"),
            // Rule 508.4: it enters attacking.
            Effect::PutIntoCombatAttacking(Objects::named("created")),
            // Rule 511.2: at end of combat.
            Effect::Delayed {
                at: DelayedAt::EndOfCombat,
                effect: Box::new(Effect::exile(Objects::named("created"))), targets: vec![], this_turn: false,
            },
        ]))
        .with_text("Whenever Kari Zev attacks, create Ragavan, a legendary 2/1 red Monkey creature token. Ragavan enters tapped and attacking. Exile that token at end of combat."),
    )
}
