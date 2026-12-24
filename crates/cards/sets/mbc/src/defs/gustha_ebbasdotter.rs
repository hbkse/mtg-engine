use crate::helpers::*;
use crate::ids::GUSTHA_EBBASDOTTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Gustha Ebbasdotter: Protection from red
// Whenever you cast your first spell during each opponent's turn, draw three cards, then put two cards from your hand on top of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUSTHA_EBBASDOTTER,
        "Gustha Ebbasdotter",
        "{3}{U}{U}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_ability(protection_from(Color::Red))
    .with_ability(
        Ability::triggered(
            first_spell_on_opponents_turn(),
            vec![],
            Effect::seq(vec![
                Effect::draw(3),
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_hand().you_control(),
                    count: Amount::Fixed(2),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                Effect::PutIntoLibrary {
                    what: Objects::named("chosen"),
                    position: LibraryPosition::TopInAnyOrder,
                },
            ]),
        )
        .with_text("Whenever you cast your first spell during each opponent's turn, draw three cards, then put two cards from your hand on top of your library in any order."),
    )
}
