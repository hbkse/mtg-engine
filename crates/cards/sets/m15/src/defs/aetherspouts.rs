use crate::ids::AETHERSPOUTS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Aetherspouts: For each attacking creature, its owner puts it on their choice of the top or bottom of their library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AETHERSPOUTS, "Aetherspouts", "{3}{U}{U}").spell(
        vec![],
        // Rule 401.4: each owner chooses top or bottom (and the order) for
        // their own attackers; they all move at once.
        Effect::PutIntoLibrary {
            what: Objects::Matching(ObjectFilter::creature().attacking()),
            position: LibraryPosition::OwnerChooses,
        },
    )
}
