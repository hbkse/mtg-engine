use crate::ids::DELIBERATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Deliberate: Scry 2, then draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DELIBERATE, "Deliberate", "{1}{U}")
        .spell(vec![], Effect::seq(vec![Effect::scry(2), Effect::draw(1)]))
}
