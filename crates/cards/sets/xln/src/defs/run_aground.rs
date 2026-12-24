use crate::helpers::*;
use crate::ids::RUN_AGROUND;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Run Aground: Put target artifact or creature on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RUN_AGROUND, "Run Aground", "{3}{U}").spell(
        vec![TargetSpec::object(artifact_or_creature())],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::Top,
        },
    )
}
