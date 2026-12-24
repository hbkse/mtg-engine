use crate::helpers::*;
use crate::ids::SAWTOOTH_LOON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Sawtooth Loon: Flying
// When this creature enters, return a white or blue creature you control to its owner's hand.
// When this creature enters, draw two cards, then put two cards from your hand on the bottom of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAWTOOTH_LOON, "Sawtooth Loon", "{2}{W}{U}", &["Bird"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(return_on_enter(
            creatures_you_control().color(Color::White).color(Color::Blue),
            "When this creature enters, return a white or blue creature you control to its owner's hand.",
        ))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::seq(vec![
                    Effect::draw(2),
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::card_in_hand().you_own(),
                        2,
                    ).named("chosen"),
                    // Rule 401.4: their owner orders them.
                    Effect::PutIntoLibrary {
                        what: Objects::named("chosen"),
                        position: LibraryPosition::BottomInAnyOrder,
                    },
                ]),
            )
            .with_text("When this creature enters, draw two cards, then put two cards from your hand on the bottom of your library."),
        )
}
