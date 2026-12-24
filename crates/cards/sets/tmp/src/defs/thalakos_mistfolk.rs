use crate::helpers::*;
use crate::ids::THALAKOS_MISTFOLK;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};

// Thalakos Mistfolk: Shadow (This creature can block or be blocked by only creatures with shadow.)
// {U}: Put this creature on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THALAKOS_MISTFOLK,
        "Thalakos Mistfolk",
        "{2}{U}",
        &["Thalakos", "Illusion"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Shadow])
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
