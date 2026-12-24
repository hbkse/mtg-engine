use crate::ids::REPEL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Repel: Put target creature on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REPEL, "Repel", "{3}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::Top,
        },
    )
}
