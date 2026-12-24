use crate::helpers::*;
use crate::ids::GATHER_THE_TOWNSFOLK;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Gather the Townsfolk: Create two 1/1 white Human creature tokens.
// Fateful hour — If you have 5 or less life, create five of those tokens instead.
pub fn card() -> CardDefinition {
    let human = || token("dka", token_ids::HUMAN_1_1_WHITE);
    CardDefinition::sorcery(GATHER_THE_TOWNSFOLK, "Gather the Townsfolk", "{1}{W}").spell(
        vec![],
        Effect::if_else(
            fateful_hour(),
            Effect::create_tokens(human(), 5),
            Effect::create_tokens(human(), 2),
        ),
    )
}
