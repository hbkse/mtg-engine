use crate::ids::VIVISURGEONS_INSIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Vivisurgeon's Insight: Draw three cards. Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VIVISURGEONS_INSIGHT, "Vivisurgeon's Insight", "{3}{U}{U}").spell(
        vec![],
        Effect::seq(vec![Effect::draw(3), Effect::Proliferate]),
    )
}
