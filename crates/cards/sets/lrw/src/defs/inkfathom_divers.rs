use crate::ids::INKFATHOM_DIVERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Inkfathom Divers: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
// When this creature enters, look at the top four cards of your library, then put them back in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INKFATHOM_DIVERS,
        "Inkfathom Divers",
        "{3}{U}{U}",
        &["Merfolk", "Soldier"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Islandwalk])
    .with_ability(
        Ability::when_enters(Effect::PutIntoLibrary {
            what: Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(4)),
            },
            position: LibraryPosition::TopInAnyOrder,
        })
        .with_text("When this creature enters, look at the top four cards of your library, then put them back in any order."),
    )
}
