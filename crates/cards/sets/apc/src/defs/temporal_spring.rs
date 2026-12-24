use crate::ids::TEMPORAL_SPRING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Temporal Spring: Put target permanent on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TEMPORAL_SPRING, "Temporal Spring", "{1}{G}{U}").spell(
        vec![TargetSpec::permanent()],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::Top,
        },
    )
}
