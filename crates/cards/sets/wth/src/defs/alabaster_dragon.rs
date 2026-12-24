use crate::ids::ALABASTER_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};

// Alabaster Dragon: Flying
// When this creature dies, shuffle it into its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALABASTER_DRAGON,
        "Alabaster Dragon",
        "{4}{W}{W}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_dies(Effect::PutIntoLibrary {
            what: Objects::This,
            position: LibraryPosition::Shuffled,
        })
        .with_text("When this creature dies, shuffle it into its owner's library."),
    )
}
