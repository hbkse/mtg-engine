use crate::helpers::*;
use crate::ids::SNAKE_BASKET;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Snake Basket: {X}, Sacrifice this artifact: Create X 1/1 green Snake creature tokens. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SNAKE_BASKET, "Snake Basket", "{4}").with_ability(
        Ability::activated_sorcery(
            vec![mana("{X}"), Cost::SacrificeThis],
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("6ed", token_ids::SNAKE_1_1_GREEN)),
                count: Amount::X,
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("{X}, Sacrifice this artifact: Create X 1/1 green Snake creature tokens. Activate only as a sorcery."),
    )
}
