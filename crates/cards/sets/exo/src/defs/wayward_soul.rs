use crate::helpers::*;
use crate::ids::WAYWARD_SOUL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};

// Wayward Soul: Flying
// {U}: Put this creature on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WAYWARD_SOUL, "Wayward Soul", "{2}{U}{U}", &["Spirit"], 3, 2)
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
