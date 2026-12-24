use crate::helpers::*;
use crate::ids::GOBLIN_TRAPRUNNER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Goblin Traprunner: Whenever this creature attacks, flip three coins. For each flip you win, create a 1/1 red Goblin creature token that's tapped and attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_TRAPRUNNER,
        "Goblin Traprunner",
        "{3}{R}",
        &["Goblin"],
        4,
        2,
    )
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::flip_and_call_coins(3).named("won"),
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("mh2", token_ids::GOBLIN_1_1_RED)),
                count: Amount::named("won"),
                tapped: true,
                counters: vec![],
                attached_to: None,
            }
            .named("created"),
            // Rule 508.4: they enter attacking.
            Effect::PutIntoCombatAttacking(Objects::named("created")),
        ]))
        .with_text("Whenever this creature attacks, flip three coins. For each flip you win, create a 1/1 red Goblin creature token that's tapped and attacking."),
    )
}
