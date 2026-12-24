use crate::ids::HALLOWED_BURIAL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hallowed Burial: Put all creatures on the bottom of their owners' libraries.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HALLOWED_BURIAL, "Hallowed Burial", "{3}{W}{W}").spell(
        vec![],
        Effect::PutIntoLibrary {
            what: Objects::Matching(ObjectFilter::creature()),
            position: LibraryPosition::BottomArrangedByOwner,
        },
    )
}
