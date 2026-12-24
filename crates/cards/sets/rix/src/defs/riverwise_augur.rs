use crate::ids::RIVERWISE_AUGUR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Riverwise Augur: When this creature enters, draw three cards, then put two cards from your hand on top of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIVERWISE_AUGUR,
        "Riverwise Augur",
        "{3}{U}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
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
}
