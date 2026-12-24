use crate::helpers::*;
use crate::ids::TRIP_UP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Trip Up: Target nonland permanent's owner puts it on their choice of the top or bottom of their library.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRIP_UP, "Trip Up", "{3}{U}")
        .spell(
            vec![TargetSpec::object(nonland_permanent())],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::OwnerChooses,
            },
        )
        .with_ability(Ability::cycling("{2}"))
}
