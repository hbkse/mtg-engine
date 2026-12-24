use crate::ids::FELDONS_CANE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Feldon's Cane: {T}, Exile this artifact: Shuffle your graveyard into your library.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FELDONS_CANE, "Feldon's Cane", "{1}").with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::ExileThis],
            vec![],
            Effect::PutIntoLibrary {
                what: Objects::Matching(ObjectFilter::card_in_graveyard().you_control()),
                position: LibraryPosition::Shuffled,
            },
        )
        .with_text("{T}, Exile this artifact: Shuffle your graveyard into your library."),
    )
}
