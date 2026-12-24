use crate::helpers::*;
use crate::ids::RIVERWALK_TECHNIQUE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Riverwalk Technique: Choose one —
// • The owner of target nonland permanent puts it on their choice of the top or bottom of their library.
// • Counter target noncreature spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RIVERWALK_TECHNIQUE, "Riverwalk Technique", "{3}{U}").modal(vec![
        (
            vec![TargetSpec::object(nonland_permanent())],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::OwnerChooses,
            },
        ),
        (vec![TargetSpec::noncreature_spell()], Effect::counter(0)),
    ])
}
