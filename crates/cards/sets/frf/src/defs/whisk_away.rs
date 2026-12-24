use crate::ids::WHISK_AWAY;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Whisk Away: Put target attacking or blocking creature on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WHISK_AWAY, "Whisk Away", "{2}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().any_of(vec![
            ObjectFilter::creature().attacking(),
            ObjectFilter::creature().is_blocking(),
        ]))],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::Top,
        },
    )
}
