use crate::helpers::*;
use crate::ids::TAKE_UP_ARMS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Take Up Arms: Create three 1/1 white Warrior creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TAKE_UP_ARMS, "Take Up Arms", "{4}{W}").spell(
        vec![],
        Effect::create_tokens(token("ktk", token_ids::WARRIOR_1_1_WHITE), 3),
    )
}
