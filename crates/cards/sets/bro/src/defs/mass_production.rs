use crate::helpers::*;
use crate::ids::MASS_PRODUCTION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mass Production: Create four 1/1 colorless Soldier artifact creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MASS_PRODUCTION, "Mass Production", "{5}{W}").spell(
        vec![],
        Effect::create_tokens(token("bro", token_ids::SOLDIER_1_1_COLORLESS), 4),
    )
}
