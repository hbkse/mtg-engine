use crate::helpers::*;
use crate::ids::ICATIAN_TOWN;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Icatian Town: Create four 1/1 white Citizen creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ICATIAN_TOWN, "Icatian Town", "{5}{W}").spell(
        vec![],
        Effect::create_tokens(token("5ed", token_ids::CITIZEN_1_1_WHITE), 4),
    )
}
