use crate::ids::PARADIGM_SHIFT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Paradigm Shift: Exile all cards from your library. Then shuffle your graveyard into your library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PARADIGM_SHIFT, "Paradigm Shift", "{1}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(ObjectFilter::card_in_library().you_own())),
            Effect::PutIntoLibrary {
                what: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
                position: LibraryPosition::Shuffled,
            },
        ]),
    )
}
