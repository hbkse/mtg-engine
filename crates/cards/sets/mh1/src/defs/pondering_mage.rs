use crate::ids::PONDERING_MAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Pondering Mage: When this creature enters, look at the top three cards of your library, then put them back in any order. You may shuffle. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PONDERING_MAGE, "Pondering Mage", "{3}{U}{U}", &["Human", "Wizard"], 3, 4).with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(3)),
                },
                position: LibraryPosition::TopInAnyOrder,
            },
            Effect::Optional {
                effect: Box::new(Effect::Shuffle {
                    player: PlayerRef::Controller,
                }),
            },
            Effect::draw(1),
        ]))
        .with_text("When this creature enters, look at the top three cards of your library, then put them back in any order. You may shuffle. Draw a card."),
    )
}
