use crate::helpers::*;
use crate::ids::ENHANCED_AWARENESS;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Enhanced Awareness: Draw three cards, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ENHANCED_AWARENESS, "Enhanced Awareness", "{4}{U}")
        .spell(vec![], Effect::seq(vec![Effect::draw(3), discard(1)]))
}
