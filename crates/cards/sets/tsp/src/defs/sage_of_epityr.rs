use crate::ids::SAGE_OF_EPITYR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Sage of Epityr: When this creature enters, look at the top four cards of your library, then put them back in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAGE_OF_EPITYR, "Sage of Epityr", "{U}", &["Human", "Wizard"], 1, 1)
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
