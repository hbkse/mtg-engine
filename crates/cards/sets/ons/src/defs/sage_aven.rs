use crate::ids::SAGE_AVEN;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};

// Sage Aven: Flying (This creature can't be blocked except by creatures with flying or reach.)
// When this creature enters, look at the top four cards of your library, then put them back in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAGE_AVEN,
        "Sage Aven",
        "{3}{U}",
        &["Bird", "Wizard"],
        1,
        3,
    )
    .with_keywords(&[Flying])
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
