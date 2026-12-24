use crate::helpers::*;
use crate::ids::FENCER_CLIQUE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};

// Fencer Clique: Flying
// {U}: Put this creature on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FENCER_CLIQUE,
        "Fencer Clique",
        "{2}{U}{U}",
        &["Faerie", "Soldier"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::Top,
            },
        )
        .with_text("{U}: Put this creature on top of its owner's library."),
    )
}
