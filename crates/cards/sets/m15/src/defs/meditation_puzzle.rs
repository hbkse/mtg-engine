use crate::ids::MEDITATION_PUZZLE;
use mtg_engine_core::ability::Keyword::Convoke;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Meditation Puzzle: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// You gain 8 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MEDITATION_PUZZLE, "Meditation Puzzle", "{3}{W}{W}")
        .with_keywords(&[Convoke])
        .spell(vec![], Effect::gain_life(8))
}
