use crate::helpers::*;
use crate::ids::GOBLIN_RALLY;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Goblin Rally: Create four 1/1 red Goblin creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GOBLIN_RALLY, "Goblin Rally", "{3}{R}{R}").spell(
        vec![],
        Effect::create_tokens(token("rtr", token_ids::GOBLIN_1_1_RED), 4),
    )
}
