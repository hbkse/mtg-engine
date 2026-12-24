use crate::helpers::*;
use crate::ids::CAPTAINS_CALL;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Captain's Call: Create three 1/1 white Soldier creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CAPTAINS_CALL, "Captain's Call", "{3}{W}").spell(
        vec![],
        Effect::create_tokens(token("m13", token_ids::SOLDIER_1_1_WHITE), 3),
    )
}
