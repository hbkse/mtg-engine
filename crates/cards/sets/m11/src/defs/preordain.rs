use crate::ids::PREORDAIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Preordain: Scry 2, then draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PREORDAIN, "Preordain", "{U}")
        .spell(vec![], Effect::seq(vec![Effect::scry(2), Effect::draw(1)]))
}
