use crate::helpers::*;
use crate::ids::CATALOG;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Catalog: Draw two cards, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CATALOG, "Catalog", "{2}{U}")
        .spell(vec![], Effect::seq(vec![Effect::draw(2), discard(1)]))
}
