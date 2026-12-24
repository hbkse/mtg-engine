use crate::ids::TAMIYOS_EPIPHANY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tamiyo's Epiphany: Scry 4, then draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TAMIYOS_EPIPHANY, "Tamiyo's Epiphany", "{3}{U}")
        .spell(vec![], Effect::seq(vec![Effect::scry(4), Effect::draw(2)]))
}
