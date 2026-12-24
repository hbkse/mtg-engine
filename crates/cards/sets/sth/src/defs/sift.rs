use crate::helpers::*;
use crate::ids::SIFT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sift: Draw three cards, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SIFT, "Sift", "{3}{U}")
        .spell(vec![], Effect::seq(vec![Effect::draw(3), discard(1)]))
}
