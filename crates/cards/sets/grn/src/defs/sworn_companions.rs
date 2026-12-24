use crate::helpers::*;
use crate::ids::SWORN_COMPANIONS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sworn Companions: Create two 1/1 white Soldier creature tokens with lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SWORN_COMPANIONS, "Sworn Companions", "{2}{W}").spell(
        vec![],
        Effect::create_tokens(token("grn", token_ids::SOLDIER_1_1_WHITE_LIFELINK), 2),
    )
}
