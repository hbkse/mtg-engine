use crate::helpers::*;
use crate::ids::RELEASE_THE_DOGS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Release the Dogs: Create four 1/1 white Dog creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RELEASE_THE_DOGS, "Release the Dogs", "{3}{W}").spell(
        vec![],
        Effect::create_tokens(token("fdn", token_ids::DOG_1_1_WHITE), 4),
    )
}
