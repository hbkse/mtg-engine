use crate::ids::RECLAIM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reclaim: Put target card from your graveyard on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RECLAIM, "Reclaim", "{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().you_own(),
        )],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::Top,
        },
    )
}
