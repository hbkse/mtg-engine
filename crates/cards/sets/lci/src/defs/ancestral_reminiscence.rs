use crate::helpers::*;
use crate::ids::ANCESTRAL_REMINISCENCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ancestral Reminiscence: Draw three cards, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ANCESTRAL_REMINISCENCE, "Ancestral Reminiscence", "{3}{U}")
        .spell(vec![], Effect::seq(vec![Effect::draw(3), discard(1)]))
}
