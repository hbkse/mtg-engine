use crate::helpers::*;
use crate::ids::SOKKAS_SWORD_TRAINING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Sokka's Sword Training: Target creature gets +2/+2 until end of turn.
// Create a Clue token. (It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(SOKKAS_SWORD_TRAINING, "Sokka's Sword Training", "{1}{W}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![Effect::pump(0, 2, 2), create_clue()]),
        )
}
