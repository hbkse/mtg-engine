use crate::helpers::*;
use crate::ids::MASTERS_CALL;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Master's Call: Create two 1/1 colorless Myr artifact creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MASTERS_CALL, "Master's Call", "{2}{W}").spell(
        vec![],
        Effect::create_tokens(token("mbs", token_ids::MYR_1_1_COLORLESS), 2),
    )
}
