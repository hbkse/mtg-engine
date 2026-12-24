use crate::helpers::token;
use crate::ids::ALLIED_REINFORCEMENTS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Allied Reinforcements: Create two 2/2 white Knight Ally creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ALLIED_REINFORCEMENTS, "Allied Reinforcements", "{3}{W}").spell(
        vec![],
        Effect::create_tokens(token("ogw", token_ids::KNIGHT_ALLY), 2),
    )
}
