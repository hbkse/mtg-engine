use crate::helpers::*;
use crate::ids::CALL_THE_CAVALRY;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Call the Cavalry: Create two 2/2 white Knight creature tokens with vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CALL_THE_CAVALRY, "Call the Cavalry", "{3}{W}").spell(
        vec![],
        Effect::create_tokens(token("dom", token_ids::KNIGHT_2_2_WHITE_VIGILANCE), 2),
    )
}
