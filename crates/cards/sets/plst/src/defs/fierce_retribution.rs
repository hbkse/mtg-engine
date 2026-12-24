use crate::ids::FIERCE_RETRIBUTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fierce Retribution: Cleave {5}{W} (You may cast this spell for its cleave cost. If you do, remove the words in square brackets.)
// Destroy target [attacking] creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FIERCE_RETRIBUTION, "Fierce Retribution", "{1}{W}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::Destroy(Objects::Target(0)),
        )
        // Rule 702.148: without the bracketed words.
        .with_cleave(
            "{5}{W}",
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
}
