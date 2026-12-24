use crate::helpers::*;
use crate::ids::CALL_TO_THE_FEAST;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Call to the Feast: Create three 1/1 white Vampire creature tokens with lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CALL_TO_THE_FEAST, "Call to the Feast", "{2}{W}{B}").spell(
        vec![],
        Effect::create_tokens(token("xln", token_ids::VAMPIRE_1_1_WHITE), 3),
    )
}
