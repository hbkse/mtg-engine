use crate::helpers::*;
use crate::ids::INSCRIBED_TABLET;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Inscribed Tablet: {1}, {T}, Sacrifice this artifact: Reveal the top five cards of your library. Put a land card from among them into your hand and the rest on the bottom of your library in a random order. If you didn't put a card into your hand this way, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(INSCRIBED_TABLET, "Inscribed Tablet", "{1}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![
                    Effect::Reveal(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(5)),
                    }),
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::TopOfLibrary(5),
                        filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                        min: 1,
                        max: 1,
                        destination: CardDestination::Hand,
                        rest: RestDestination::BottomOfLibraryRandomOrder,
                        together: vec![],
                    }.named("taken"),
                    Effect::when(
                        Condition::AmountEquals {
                            amount: Amount::named("taken"),
                            n: 0,
                        },
                        Effect::draw(1),
                    ),
                ]),
            )
            .with_text("{1}, {T}, Sacrifice this artifact: Reveal the top five cards of your library. Put a land card from among them into your hand and the rest on the bottom of your library in a random order. If you didn't put a card into your hand this way, draw a card."),
        )
}
