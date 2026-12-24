use crate::helpers::*;
use crate::ids::CALL_OF_THE_CONCLAVE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Call of the Conclave: Create a 3/3 green Centaur creature token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CALL_OF_THE_CONCLAVE, "Call of the Conclave", "{G}{W}").spell(
        vec![],
        Effect::create_tokens(token("rtr", token_ids::CENTAUR_3_3_GREEN), 1),
    )
}
