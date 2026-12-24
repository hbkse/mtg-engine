use crate::helpers::*;
use crate::ids::RAIN_OF_REVELATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Rain of Revelation: Draw three cards, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAIN_OF_REVELATION, "Rain of Revelation", "{3}{U}")
        .spell(vec![], Effect::seq(vec![Effect::draw(3), discard(1)]))
}
