use crate::ids::FALLOW_EARTH;
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fallow Earth: Put target land on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FALLOW_EARTH, "Fallow Earth", "{2}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(Land),
        )],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::Top,
        },
    )
}
