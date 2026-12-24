use crate::helpers::nonland_permanent;
use crate::ids::ALCHEMISTS_RETRIEVAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Alchemist's Retrieval: Cleave {1}{U} (You may cast this spell for its cleave cost. If you do, remove the words in square brackets.)
// Return target nonland permanent [you control] to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ALCHEMISTS_RETRIEVAL, "Alchemist's Retrieval", "{U}")
        .spell(
            vec![TargetSpec::object(nonland_permanent().you_control())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_cleave(
            "{1}{U}",
            vec![TargetSpec::object(nonland_permanent())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
}
