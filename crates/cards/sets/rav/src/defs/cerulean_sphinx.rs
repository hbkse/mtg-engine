use crate::helpers::*;
use crate::ids::CERULEAN_SPHINX;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};

// Cerulean Sphinx: Flying
// {U}: This creature's owner shuffles it into their library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CERULEAN_SPHINX,
        "Cerulean Sphinx",
        "{4}{U}{U}",
        &["Sphinx"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::Shuffled,
            },
        )
        .with_text("{U}: This creature's owner shuffles it into their library."),
    )
}
