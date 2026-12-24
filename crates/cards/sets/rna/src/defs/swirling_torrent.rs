use crate::ids::SWIRLING_TORRENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Swirling Torrent: Choose one or both —
// • Put target creature on top of its owner's library.
// • Return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SWIRLING_TORRENT, "Swirling Torrent", "{5}{U}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::creature()],
                    Effect::PutIntoLibrary {
                        what: Objects::Target(0),
                        position: LibraryPosition::Top,
                    },
                ),
                (
                    vec![TargetSpec::creature()],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
            ],
        )
        .choosing_at_least(1)
}
