use crate::helpers::*;
use crate::ids::KNIGHT_WATCH;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Knight Watch: Create two 2/2 white Knight creature tokens with vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KNIGHT_WATCH, "Knight Watch", "{4}{W}").spell(
        vec![],
        Effect::create_tokens(token("gtc", token_ids::KNIGHT_2_2_WHITE_VIGILANCE), 2),
    )
}
