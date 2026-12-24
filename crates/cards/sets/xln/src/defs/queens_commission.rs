use crate::helpers::*;
use crate::ids::QUEENS_COMMISSION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Queen's Commission: Create two 1/1 white Vampire creature tokens with lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(QUEENS_COMMISSION, "Queen's Commission", "{2}{W}").spell(
        vec![],
        Effect::create_tokens(token("xln", token_ids::VAMPIRE_1_1_WHITE), 2),
    )
}
