use crate::ids::WEAVE_FATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Weave Fate: Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WEAVE_FATE, "Weave Fate", "{3}{U}").spell(vec![], Effect::draw(2))
}
