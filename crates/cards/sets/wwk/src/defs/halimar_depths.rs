use crate::ids::HALIMAR_DEPTHS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Halimar Depths: This land enters tapped.
// When this land enters, look at the top three cards of your library, then put them back in any order.
// {T}: Add {U}.
pub fn card() -> CardDefinition {
    CardDefinition::land(HALIMAR_DEPTHS, "Halimar Depths")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::when_enters(Effect::PutIntoLibrary {
                what: Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(3)),
                },
                position: LibraryPosition::TopInAnyOrder,
            })
            .with_text("When this land enters, look at the top three cards of your library, then put them back in any order."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Blue))
}
