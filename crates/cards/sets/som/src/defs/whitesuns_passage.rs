use crate::ids::WHITESUNS_PASSAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Whitesun's Passage: You gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WHITESUNS_PASSAGE, "Whitesun's Passage", "{1}{W}")
        .spell(vec![], Effect::gain_life(5))
}
