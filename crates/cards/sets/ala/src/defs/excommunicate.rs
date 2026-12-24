use crate::ids::EXCOMMUNICATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Excommunicate: Put target creature on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXCOMMUNICATE, "Excommunicate", "{2}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::Top,
        },
    )
}
