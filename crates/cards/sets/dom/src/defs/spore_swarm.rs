use crate::helpers::*;
use crate::ids::SPORE_SWARM;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Spore Swarm: Create three 1/1 green Saproling creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPORE_SWARM, "Spore Swarm", "{3}{G}").spell(
        vec![],
        Effect::create_tokens(token("dom", token_ids::SAPROLING), 3),
    )
}
