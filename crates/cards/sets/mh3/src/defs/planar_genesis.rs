use crate::ids::PLANAR_GENESIS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Planar Genesis: Look at the top four cards of your library. You may put a land card from among them onto the battlefield tapped. If you don't, put a card from among them into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PLANAR_GENESIS, "Planar Genesis", "{G}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::call(
                "looked",
                Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(4)),
                },
            ),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(4),
                filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                min: 0,
                max: 1,
                destination: CardDestination::BattlefieldTapped,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("land"),
            Effect::if_else(
                Condition::AmountAtLeast {
                    amount: Amount::named("land"),
                    n: 1,
                },
                // The land is a new object (400.7): the other three.
                Effect::PutIntoLibrary {
                    what: Objects::Matching(
                        ObjectFilter::card_in_library().among(Objects::named("looked")),
                    ),
                    position: LibraryPosition::BottomInRandomOrder,
                },
                // Nothing moved: they are still the top four.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(4),
                    filter: ObjectFilter::card_in_library(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            ),
        ]),
    )
}
