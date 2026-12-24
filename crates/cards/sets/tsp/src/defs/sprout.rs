use crate::helpers::*;
use crate::ids::SPROUT;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sprout: Create a 1/1 green Saproling creature token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPROUT, "Sprout", "{G}").spell(
        vec![],
        Effect::create_tokens(token("tsp", token_ids::SAPROLING), 1),
    )
}
