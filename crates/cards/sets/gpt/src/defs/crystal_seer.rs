use crate::helpers::*;
use crate::ids::CRYSTAL_SEER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};

// Crystal Seer: When this creature enters, look at the top four cards of your library, then put them back in any order.
// {4}{U}: Return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRYSTAL_SEER,
        "Crystal Seer",
        "{4}{U}",
        &["Vedalken", "Wizard"],
        2,
        2,
    )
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
    .with_ability(
        Ability::activated(
            vec![mana("{4}{U}")],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("{4}{U}: Return this creature to its owner's hand."),
    )
}
