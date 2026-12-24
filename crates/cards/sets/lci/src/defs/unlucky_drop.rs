use crate::helpers::*;
use crate::ids::UNLUCKY_DROP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Unlucky Drop: Target artifact or creature's owner puts it on their choice of the top or bottom of their library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNLUCKY_DROP, "Unlucky Drop", "{3}{U}").spell(
        vec![TargetSpec::object(artifact_or_creature())],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::OwnerChooses,
        },
    )
}
