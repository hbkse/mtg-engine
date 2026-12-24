use crate::ids::BEACON_OF_DESTRUCTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Beacon of Destruction: Beacon of Destruction deals 5 damage to any target. Shuffle Beacon of Destruction into its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BEACON_OF_DESTRUCTION, "Beacon of Destruction", "{3}{R}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::damage(5, 0),
            // Rule 608.2n: the resolving spell is shuffled into its owner's
            // library instead of going to the graveyard.
            Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::Shuffled,
            },
        ]),
    )
}
