use crate::helpers::*;
use crate::ids::DRAGON_FODDER;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Dragon Fodder: Create two 1/1 red Goblin creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DRAGON_FODDER, "Dragon Fodder", "{1}{R}").spell(
        vec![],
        Effect::create_tokens(token("fdn", token_ids::GOBLIN_1_1_RED), 2),
    )
}
