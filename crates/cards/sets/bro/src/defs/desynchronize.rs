use crate::helpers::*;
use crate::ids::DESYNCHRONIZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Desynchronize: Target nonland permanent's owner puts it on their choice of the top or bottom of their library. Scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DESYNCHRONIZE, "Desynchronize", "{4}{U}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::OwnerChooses,
            },
            Effect::scry(2),
        ]),
    )
}
