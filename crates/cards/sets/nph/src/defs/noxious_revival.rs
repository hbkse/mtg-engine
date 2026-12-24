use crate::ids::NOXIOUS_REVIVAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Noxious Revival: ({G/P} can be paid with either {G} or 2 life.)
// Put target card from a graveyard on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NOXIOUS_REVIVAL, "Noxious Revival", "{G/P}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::Top,
        },
    )
}
