use crate::helpers::*;
use crate::ids::JOIN_THE_RANKS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Join the Ranks: Create two 1/1 white Soldier Ally creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::instant(JOIN_THE_RANKS, "Join the Ranks", "{3}{W}").spell(
        vec![],
        Effect::create_tokens(token("wwk", token_ids::SOLDIER_ALLY), 2),
    )
}
