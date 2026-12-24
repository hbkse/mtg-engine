use crate::ids::INTRODUCTION_TO_PROPHECY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Introduction to Prophecy: Scry 2, then draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INTRODUCTION_TO_PROPHECY, "Introduction to Prophecy", "{3}")
        .with_subtypes(&["Lesson"])
        .spell(vec![], Effect::seq(vec![Effect::scry(2), Effect::draw(1)]))
}
