use crate::helpers::*;
use crate::ids::DANCE_WITH_DEVILS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Dance with Devils: Create two 1/1 red Devil creature tokens. They have "When this token dies, it deals 1 damage to any target."
pub fn card() -> CardDefinition {
    CardDefinition::instant(DANCE_WITH_DEVILS, "Dance with Devils", "{3}{R}").spell(
        vec![],
        Effect::create_tokens(token("soi", token_ids::DEVIL), 2),
    )
}
