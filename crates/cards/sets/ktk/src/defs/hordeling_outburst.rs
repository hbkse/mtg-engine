use crate::helpers::*;
use crate::ids::HORDELING_OUTBURST;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Hordeling Outburst: Create three 1/1 red Goblin creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HORDELING_OUTBURST, "Hordeling Outburst", "{1}{R}{R}").spell(
        vec![],
        Effect::create_tokens(token("ktk", token_ids::GOBLIN_1_1_RED), 3),
    )
}
