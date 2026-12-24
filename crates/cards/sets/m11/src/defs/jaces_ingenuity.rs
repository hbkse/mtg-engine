use crate::ids::JACES_INGENUITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Jace's Ingenuity: Draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(JACES_INGENUITY, "Jace's Ingenuity", "{3}{U}{U}")
        .spell(vec![], Effect::draw(3))
}
