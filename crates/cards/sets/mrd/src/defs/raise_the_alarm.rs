use crate::helpers::*;
use crate::ids::RAISE_THE_ALARM;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Raise the Alarm: Create two 1/1 white Soldier creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAISE_THE_ALARM, "Raise the Alarm", "{1}{W}").spell(
        vec![],
        Effect::create_tokens(token("m15", token_ids::SOLDIER_1_1_WHITE), 2),
    )
}
