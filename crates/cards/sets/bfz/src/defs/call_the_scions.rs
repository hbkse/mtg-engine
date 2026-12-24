use crate::helpers::*;
use crate::ids::CALL_THE_SCIONS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Call the Scions: Devoid (This card has no color.)
// Create two 1/1 colorless Eldrazi Scion creature tokens. They have "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CALL_THE_SCIONS, "Call the Scions", "{2}{G}")
        .devoid()
        .spell(
            vec![],
            Effect::create_tokens(token("bfz", token_ids::ELDRAZI_SCION), 2),
        )
}
