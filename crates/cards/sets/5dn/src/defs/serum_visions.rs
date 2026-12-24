use crate::ids::SERUM_VISIONS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Serum Visions: Draw a card. Scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SERUM_VISIONS, "Serum Visions", "{U}")
        .spell(vec![], Effect::seq(vec![Effect::draw(1), Effect::scry(2)]))
}
