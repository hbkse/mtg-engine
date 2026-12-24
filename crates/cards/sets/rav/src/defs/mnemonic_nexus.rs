use crate::ids::MNEMONIC_NEXUS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Mnemonic Nexus: Each player shuffles their graveyard into their library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MNEMONIC_NEXUS, "Mnemonic Nexus", "{3}{U}").spell(
        vec![],
        Effect::ForEachPlayer {
            players: PlayerRef::EachPlayer,
            effect: Box::new(Effect::PutIntoLibrary {
                what: Objects::Matching(
                    ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ThatPlayer),
                ),
                position: LibraryPosition::Shuffled,
            }),
        },
    )
}
