use crate::helpers::*;
use crate::ids::RALS_REINFORCEMENTS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ral's Reinforcements: Create two 1/1 blue and red Elemental creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RALS_REINFORCEMENTS, "Ral's Reinforcements", "{1}{R}").spell(
        vec![],
        Effect::create_tokens(token("mom", token_ids::ELEMENTAL_1_1_BLUE_RED), 2),
    )
}
