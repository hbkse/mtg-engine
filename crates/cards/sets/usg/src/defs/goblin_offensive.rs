use crate::helpers::*;
use crate::ids::GOBLIN_OFFENSIVE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Goblin Offensive: Create X 1/1 red Goblin creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GOBLIN_OFFENSIVE, "Goblin Offensive", "{X}{1}{R}{R}").spell(
        vec![],
        Effect::create_tokens_for(
            PlayerRef::Controller,
            token("fdn", token_ids::GOBLIN_1_1_RED),
            Amount::X,
        ),
    )
}
