use crate::ids::BEACON_OF_IMMORTALITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Beacon of Immortality: Double target player's life total. Shuffle Beacon of Immortality into its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BEACON_OF_IMMORTALITY, "Beacon of Immortality", "{5}{W}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::double_life(PlayerRef::Target(0)),
            Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::Shuffled,
            },
        ]),
    )
}
