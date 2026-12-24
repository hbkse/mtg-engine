use crate::helpers::*;
use crate::ids::DEVILS_PLAYGROUND;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Devils' Playground: Create four 1/1 red Devil creature tokens. They have "When this token dies, it deals 1 damage to any target."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEVILS_PLAYGROUND, "Devils' Playground", "{4}{R}{R}").spell(
        vec![],
        Effect::create_tokens(token("soi", token_ids::DEVIL), 4),
    )
}
