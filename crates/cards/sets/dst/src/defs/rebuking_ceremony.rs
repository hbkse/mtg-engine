use crate::helpers::*;
use crate::ids::REBUKING_CEREMONY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::LibraryPosition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Rebuking Ceremony: Put two target artifacts on top of their owners' libraries.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REBUKING_CEREMONY, "Rebuking Ceremony", "{3}{G}{G}").spell(
        vec![
            TargetSpec::object(artifact()),
            TargetSpec::object(artifact()).different_from_target(0),
        ],
        Effect::PutIntoLibrary {
            what: Objects::EachTarget,
            position: LibraryPosition::Top,
        },
    )
}
