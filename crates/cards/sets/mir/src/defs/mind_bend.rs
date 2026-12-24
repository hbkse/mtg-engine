use crate::ids::MIND_BEND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mind Bend: Change the text of target permanent by replacing all instances of one color word with another or one basic land type with another. (For example, you may change "nonblack creature" to "nongreen creature" or "forestwalk" to "islandwalk." This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MIND_BEND, "Mind Bend", "{U}").spell(
        vec![TargetSpec::permanent()],
        // Rule 612.1.
        Effect::change_text_words(Objects::Target(0), None),
    )
}
