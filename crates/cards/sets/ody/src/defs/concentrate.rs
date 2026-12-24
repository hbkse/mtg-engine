use crate::ids::CONCENTRATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Concentrate: Draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CONCENTRATE, "Concentrate", "{2}{U}{U}").spell(vec![], Effect::draw(3))
}
