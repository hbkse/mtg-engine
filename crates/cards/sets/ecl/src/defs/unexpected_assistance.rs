use crate::helpers::*;
use crate::ids::UNEXPECTED_ASSISTANCE;
use mtg_engine_core::ability::Keyword::Convoke;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Unexpected Assistance: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Draw three cards, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNEXPECTED_ASSISTANCE, "Unexpected Assistance", "{3}{U}{U}")
        .with_keywords(&[Convoke])
        .spell(vec![], Effect::seq(vec![Effect::draw(3), discard(1)]))
}
