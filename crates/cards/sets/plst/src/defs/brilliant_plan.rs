use crate::ids::BRILLIANT_PLAN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Brilliant Plan: Draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BRILLIANT_PLAN, "Brilliant Plan", "{4}{U}")
        .spell(vec![], Effect::draw(3))
}
