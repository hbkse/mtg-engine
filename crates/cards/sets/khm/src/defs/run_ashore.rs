use crate::helpers::*;
use crate::ids::RUN_ASHORE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Run Ashore: Choose one or both —
// • The owner of target nonland permanent puts it on their choice of the top or bottom of their library.
// • Return target nonland permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RUN_ASHORE, "Run Ashore", "{4}{U}{U}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::object(nonland_permanent())],
                    Effect::PutIntoLibrary {
                        what: Objects::Target(0),
                        position: LibraryPosition::OwnerChooses,
                    },
                ),
                (
                    vec![TargetSpec::object(nonland_permanent())],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
            ],
        )
        .choosing_at_least(1)
}
