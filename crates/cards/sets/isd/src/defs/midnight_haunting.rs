use crate::helpers::*;
use crate::ids::MIDNIGHT_HAUNTING;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Midnight Haunting: Create two 1/1 white Spirit creature tokens with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MIDNIGHT_HAUNTING, "Midnight Haunting", "{2}{W}").spell(
        vec![],
        Effect::create_tokens(token("isd", token_ids::SPIRIT_1_1_WHITE_FLYING), 2),
    )
}
