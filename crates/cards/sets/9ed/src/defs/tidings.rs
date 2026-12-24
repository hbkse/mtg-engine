use crate::ids::TIDINGS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tidings: Draw four cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TIDINGS, "Tidings", "{3}{U}{U}").spell(vec![], Effect::draw(4))
}
