use crate::ids::NATURAL_OBSOLESCENCE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Natural Obsolescence: Put target artifact on the bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NATURAL_OBSOLESCENCE, "Natural Obsolescence", "{1}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::Bottom,
        },
    )
}
