use crate::helpers::*;
use crate::ids::KRENKOS_COMMAND;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Krenko's Command: Create two 1/1 red Goblin creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KRENKOS_COMMAND, "Krenko's Command", "{1}{R}").spell(
        vec![],
        Effect::create_tokens(token("m13", token_ids::GOBLIN_1_1_RED), 2),
    )
}
