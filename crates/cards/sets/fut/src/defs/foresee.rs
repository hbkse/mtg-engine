use crate::ids::FORESEE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Foresee: Scry 4, then draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FORESEE, "Foresee", "{3}{U}")
        .spell(vec![], Effect::seq(vec![Effect::scry(4), Effect::draw(2)]))
}
