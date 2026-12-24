use crate::helpers::*;
use crate::ids::LEONIN_WARLEADER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Leonin Warleader: Whenever this creature attacks, create two 1/1 white Cat creature tokens with lifelink that are tapped and attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEONIN_WARLEADER,
        "Leonin Warleader",
        "{2}{W}{W}",
        &["Cat", "Soldier"],
        4,
        4,
    )
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("m19", token_ids::CAT_1_1_WHITE_LIFELINK)),
                count: 2.into(),
                tapped: true,
                counters: vec![],
                attached_to: None,
            }.named("created"),
            // Rule 508.4: they enter attacking.
            Effect::PutIntoCombatAttacking(Objects::named("created")),
        ]))
        .with_text("Whenever this creature attacks, create two 1/1 white Cat creature tokens with lifelink that are tapped and attacking."),
    )
}
