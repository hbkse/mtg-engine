use crate::ids::PONDER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};

// Ponder: Look at the top three cards of your library, then put them back in any order. You may shuffle.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PONDER, "Ponder", "{U}").spell(
        vec![],
        Effect::seq(vec![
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
        ]),
    )
}
