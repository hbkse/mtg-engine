use crate::ids::REMINISCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reminisce: Target player shuffles their graveyard into their library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REMINISCE, "Reminisce", "{2}{U}").spell(
        vec![TargetSpec::player()],
        Effect::PutIntoLibrary {
            what: Objects::Matching(ObjectFilter::card_in_graveyard().controlled_by_target(0)),
            position: LibraryPosition::Shuffled,
        },
    )
}
