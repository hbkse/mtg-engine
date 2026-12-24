use crate::ids::SYLVAN_LIBRARY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Effect, LibraryPosition, Objects, PlayerRef, ResolutionCost,
};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, ObjectFilter};
use mtg_engine_core::turn::Step;

// Sylvan Library: At the beginning of your draw step, you may draw two additional cards. If you do, choose two cards in your hand drawn this turn. For each of those cards, pay 4 life or put the card on top of your library.
pub fn card() -> CardDefinition {
    // A card drawn this turn is still that object while it stays in your
    // hand (a card that changed zones is a new object, rule 400.7).
    let drawn = ObjectFilter::card_in_hand()
        .you_own()
        .events_this_turn(EventFilter::new(EventKind::Drew), EventRole::Object);
    // Choosing the second card after deciding the first gives the same
    // outcomes as choosing both first: they're the player's own cards, and
    // the order they go on top is the player's either way.
    let one = |filter: ObjectFilter| {
        Effect::seq(vec![
            Effect::choose_objects(PlayerRef::Controller, filter, 1).named("chosen"),
            // Rule 119.4: 4 life can be paid only with 4 or more life.
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Life {
                    amount: Amount::Fixed(4),
                },
                then: None,
                otherwise: Some(Box::new(Effect::PutIntoLibrary {
                    what: Objects::named("chosen"),
                    position: LibraryPosition::Top,
                })),
            },
        ])
    };
    CardDefinition::enchantment(SYLVAN_LIBRARY, "Sylvan Library", "{1}{G}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Draw, Who::You),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::draw(2),
                    one(drawn.clone()).named("chosen"),
                    one(drawn.other_than(Objects::named("chosen"))),
                ])),
            },
        )
        .with_text("At the beginning of your draw step, you may draw two additional cards. If you do, choose two cards in your hand drawn this turn. For each of those cards, pay 4 life or put the card on top of your library."),
    )
}
