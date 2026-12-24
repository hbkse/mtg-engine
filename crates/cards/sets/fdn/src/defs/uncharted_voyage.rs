use crate::ids::UNCHARTED_VOYAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Uncharted Voyage: Target creature's owner puts it on their choice of the top or bottom of their library. Surveil 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNCHARTED_VOYAGE, "Uncharted Voyage", "{3}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::OwnerChooses,
            },
            Effect::surveil(1),
        ]),
    )
}
