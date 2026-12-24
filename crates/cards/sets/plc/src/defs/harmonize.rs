use crate::ids::HARMONIZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Harmonize: Draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HARMONIZE, "Harmonize", "{2}{G}{G}").spell(vec![], Effect::draw(3))
}
