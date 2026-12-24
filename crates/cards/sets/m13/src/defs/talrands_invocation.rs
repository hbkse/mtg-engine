use crate::helpers::*;
use crate::ids::TALRANDS_INVOCATION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Talrand's Invocation: Create two 2/2 blue Drake creature tokens with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TALRANDS_INVOCATION, "Talrand's Invocation", "{2}{U}{U}").spell(
        vec![],
        Effect::create_tokens(token("m13", token_ids::DRAKE_2_2_BLUE), 2),
    )
}
