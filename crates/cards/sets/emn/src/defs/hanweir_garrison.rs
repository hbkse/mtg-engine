use crate::helpers::*;
use crate::ids::{HANWEIR_BATTLEMENTS, HANWEIR_GARRISON, HANWEIR_THE_WRITHING_TOWNSHIP};
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Hanweir Garrison: Whenever this creature attacks, create two 1/1 red Human creature tokens that are tapped and attacking.
// (Melds with Hanweir Battlements.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HANWEIR_GARRISON,
        "Hanweir Garrison",
        "{2}{R}",
        &["Human", "Soldier"],
        2,
        3,
    )
    .melds_with(HANWEIR_BATTLEMENTS, HANWEIR_THE_WRITHING_TOWNSHIP)
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("emn", token_ids::HUMAN_1_1_RED)),
                count: 2.into(),
                tapped: true,
                counters: vec![],
                attached_to: None,
            }.named("created"),
            // Rule 508.4: they enter attacking.
            Effect::PutIntoCombatAttacking(Objects::named("created")),
        ]))
        .with_text("Whenever this creature attacks, create two 1/1 red Human creature tokens that are tapped and attacking."),
    )
}
