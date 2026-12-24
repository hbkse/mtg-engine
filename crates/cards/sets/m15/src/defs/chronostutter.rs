use crate::ids::CHRONOSTUTTER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Chronostutter: Put target creature into its owner's library second from the top.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHRONOSTUTTER, "Chronostutter", "{5}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::NthFromTop(2),
        },
    )
}
