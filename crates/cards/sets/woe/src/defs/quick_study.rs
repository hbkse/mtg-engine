use crate::ids::QUICK_STUDY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Quick Study: Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(QUICK_STUDY, "Quick Study", "{2}{U}").spell(vec![], Effect::draw(2))
}
