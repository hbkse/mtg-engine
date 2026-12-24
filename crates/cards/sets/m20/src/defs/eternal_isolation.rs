use crate::ids::ETERNAL_ISOLATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Eternal Isolation: Put target creature with power 4 or greater on the bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ETERNAL_ISOLATION, "Eternal Isolation", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::Bottom,
        },
    )
}
