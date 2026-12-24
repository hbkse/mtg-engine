use crate::ids::DIVINATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Divination: Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DIVINATION, "Divination", "{2}{U}").spell(vec![], Effect::draw(2))
}
