use crate::helpers::*;
use crate::ids::THE_UNICOMPLEX;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::mana::ManaType::Black;
use mtg_engine_core::target::TargetSpec;

// The Unicomplex: This land enters tapped unless you control two or more other lands.
// When this land enters untapped, choose one —
// • Put target creature card from your graveyard on top of your library.
// • Surveil 1.
// {T}: Add {B}.
pub fn card() -> CardDefinition {
    trk_outpost(
        THE_UNICOMPLEX,
        "The Unicomplex",
        Black,
        vec![
            (
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Top,
                },
            ),
            (vec![], Effect::surveil(1)),
        ],
    )
}
