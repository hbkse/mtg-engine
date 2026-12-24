use crate::helpers::*;
use crate::ids::RUN_OUT_OF_TOWN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Run Out of Town: The owner of target nonland permanent puts it on their choice of the top or bottom of their library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RUN_OUT_OF_TOWN, "Run Out of Town", "{3}{U}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::OwnerChooses,
        },
    )
}
