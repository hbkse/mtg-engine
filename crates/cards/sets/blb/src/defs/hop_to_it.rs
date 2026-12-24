use crate::helpers::*;
use crate::ids::HOP_TO_IT;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Hop to It: Create three 1/1 white Rabbit creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HOP_TO_IT, "Hop to It", "{2}{W}").spell(
        vec![],
        Effect::create_tokens(token("blb", token_ids::RABBIT), 3),
    )
}
