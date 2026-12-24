use crate::helpers::*;
use crate::ids::WHISKERVALE_FORERUNNER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Whiskervale Forerunner: Valiant — Whenever this creature becomes the target of a spell or ability you control for the first time each turn, look at the top five cards of your library. You may reveal a creature card with mana value 3 or less from among them. You may put it onto the battlefield if it's your turn. If you don't put it onto the battlefield, put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHISKERVALE_FORERUNNER,
        "Whiskervale Forerunner",
        "{3}{W}",
        &["Mouse", "Bard"],
        3,
        4,
    )
    .with_ability(valiant(
        vec![],
        Effect::seq(vec![
            // The revealed card stays on top; the rest go to the bottom.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library()
                    .with_type(CardType::Creature)
                    .max_mana_value(3),
                min: 0,
                max: 1,
                destination: CardDestination::Stay,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            }.named("taken"),
            // Rule 701.20a.
            Effect::Reveal(Objects::named("taken")).named("revealed"),
            Effect::when(
                Condition::YourTurn,
                Effect::Optional {
                    effect: Box::new(Effect::PutOntoBattlefield {
                        what: Objects::named("revealed"),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    }),
                },
            ),
            // A card put onto the battlefield is a new object (400.7), so
            // only a card still in the library is put into the hand.
            Effect::ReturnToHand(Objects::named("revealed")),
        ]),
        "Valiant — Whenever this creature becomes the target of a spell or ability you control for the first time each turn, look at the top five cards of your library. You may reveal a creature card with mana value 3 or less from among them. You may put it onto the battlefield if it's your turn. If you don't put it onto the battlefield, put it into your hand. Put the rest on the bottom of your library in a random order.",
    ))
}
