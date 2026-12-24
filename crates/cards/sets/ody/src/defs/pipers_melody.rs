use crate::helpers::*;
use crate::ids::PIPERS_MELODY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Piper's Melody: Shuffle any number of target creature cards from your graveyard into your library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PIPERS_MELODY, "Piper's Melody", "{G}")
        // Rule 701.24: shuffled even when no card was chosen.
        .spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard()).any_number()],
            Effect::PutIntoLibrary {
                what: Objects::EachTarget,
                position: LibraryPosition::Shuffled,
            },
        )
}
