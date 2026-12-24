use crate::ids::INDEX;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};

// Index: Look at the top five cards of your library, then put them back in any order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INDEX, "Index", "{U}").spell(
        vec![],
        Effect::PutIntoLibrary {
            what: Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(5)),
            },
            position: LibraryPosition::TopInAnyOrder,
        },
    )
}
