use crate::helpers::*;
use crate::ids::DISEMPOWER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Disempower: Put target artifact or enchantment on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISEMPOWER, "Disempower", "{1}{W}").spell(
        vec![TargetSpec::object(artifact_or_enchantment())],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::Top,
        },
    )
}
