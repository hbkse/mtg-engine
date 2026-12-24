use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// A 2/3 blue and black Nightmare creature token with "Whenever this
/// creature attacks or blocks, each opponent exiles the top two cards of
/// their library."
pub fn token() -> CardDefinition {
    creature(
        "Nightmare",
        &[Color::Blue, Color::Black],
        &["Nightmare"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_attacks(),
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            vec![],
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::EachOpponent,
                count: Box::new(Amount::Fixed(2)),
            }),
        )
        .with_text("Whenever this creature attacks or blocks, each opponent exiles the top two cards of their library."),
    )
}
