use crate::ids::ICE_MAGIC;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Ice Magic: Tiered (Choose one additional cost.)
// • Blizzard — {0} — Return target creature to its owner's hand.
// • Blizzara — {2} — Target creature's owner puts it on their choice of the top or bottom of their library.
// • Blizzaga — {5}{U} — Target creature's owner shuffles it into their library.
pub fn card() -> CardDefinition {
    let into_library = |position| Effect::PutIntoLibrary {
        what: Objects::Target(0),
        position,
    };
    CardDefinition::instant(ICE_MAGIC, "Ice Magic", "{1}{U}").tiered(vec![
        (
            "{0}",
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
        (
            "{2}",
            vec![TargetSpec::creature()],
            into_library(LibraryPosition::OwnerChooses),
        ),
        (
            "{5}{U}",
            vec![TargetSpec::creature()],
            into_library(LibraryPosition::Shuffled),
        ),
    ])
}
