use crate::helpers::*;
use crate::ids::HIVE_STIRRINGS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Hive Stirrings: Create two 1/1 colorless Sliver creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HIVE_STIRRINGS, "Hive Stirrings", "{2}{W}").spell(
        vec![],
        Effect::create_tokens(token("m14", token_ids::SLIVER), 2),
    )
}
