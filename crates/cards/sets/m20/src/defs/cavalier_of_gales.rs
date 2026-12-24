use crate::ids::CAVALIER_OF_GALES;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Cavalier of Gales: Flying
// When this creature enters, draw three cards, then put two cards from your hand on top of your library in any order.
// When this creature dies, shuffle it into its owner's library, then scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAVALIER_OF_GALES,
        "Cavalier of Gales",
        "{2}{U}{U}{U}",
        &["Elemental", "Knight"],
        5,
        5,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::draw(3),
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::card_in_hand().you_control(),
                count: Amount::Fixed(2),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }.named("chosen"),
            Effect::PutIntoLibrary {
                what: Objects::named("chosen"),
                position: LibraryPosition::TopInAnyOrder,
            },
        ]))
        .with_text("When this creature enters, draw three cards, then put two cards from your hand on top of your library in any order."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::seq(vec![
                Effect::PutIntoLibrary {
                    what: Objects::Triggering,
                    position: LibraryPosition::Shuffled,
                },
                Effect::scry(2),
            ]),
        )
        .with_text("When this creature dies, shuffle it into its owner's library, then scry 2."),
    )
}
