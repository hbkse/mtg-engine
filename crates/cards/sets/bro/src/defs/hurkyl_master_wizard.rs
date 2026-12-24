use crate::ids::HURKYL_MASTER_WIZARD;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{ObjectFilter, Together};

// Hurkyl, Master Wizard: At the beginning of your end step, if you've cast a noncreature spell this turn, reveal the top five cards of your library. For each card type among noncreature spells you've cast this turn, you may put a card of that type from among the revealed cards into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let noncreature_spells =
        || EventFilter::cast(Who::You, ObjectFilter::spell().not_type(CardType::Creature));
    CardDefinition::creature(
        HURKYL_MASTER_WIZARD,
        "Hurkyl, Master Wizard",
        "{1}{U}{U}",
        &["Human", "Wizard", "Advisor"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::Happened {
                event: noncreature_spells(),
                window: Window::ThisTurn,
            },
            vec![],
            Effect::seq(vec![
                // Rule 701.20a: the cards are revealed.
                Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(5)),
                }),
                // Rules 205.2a / 608.2d: a card for each card type, each
                // filling one type (Hurkyl's rulings: noncreature spells'
                // types are artifact, battle, enchantment, instant,
                // kindred, planeswalker and sorcery).
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(5),
                    filter: ObjectFilter::card_in_library(),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![Together::OnePerCardTypeAmongEvents {
                        event: Box::new(noncreature_spells()),
                        window: Window::ThisTurn,
                    }],
                },
            ]),
        )
        .with_text("At the beginning of your end step, if you've cast a noncreature spell this turn, reveal the top five cards of your library. For each card type among noncreature spells you've cast this turn, you may put a card of that type from among the revealed cards into your hand. Put the rest on the bottom of your library in a random order."),
    )
}
