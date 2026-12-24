use crate::ids::TIME_EBB;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Time Ebb: Put target creature on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TIME_EBB, "Time Ebb", "{2}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::Top,
        },
    )
}
