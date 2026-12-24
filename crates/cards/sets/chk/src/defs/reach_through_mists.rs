use crate::ids::REACH_THROUGH_MISTS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Reach Through Mists: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REACH_THROUGH_MISTS, "Reach Through Mists", "{U}")
        .with_subtypes(&["Arcane"])
        .spell(vec![], Effect::draw(1))
}
