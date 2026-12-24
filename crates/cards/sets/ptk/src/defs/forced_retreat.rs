use crate::ids::FORCED_RETREAT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Forced Retreat: Put target creature on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FORCED_RETREAT, "Forced Retreat", "{2}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::Top,
        },
    )
}
