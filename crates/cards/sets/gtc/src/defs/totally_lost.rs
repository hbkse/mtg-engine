use crate::helpers::*;
use crate::ids::TOTALLY_LOST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Totally Lost: Put target nonland permanent on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TOTALLY_LOST, "Totally Lost", "{4}{U}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::Top,
        },
    )
}
