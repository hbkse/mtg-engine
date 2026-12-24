use crate::ids::DEFINITELY_NOT_A_TURTLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Definitely Not a Turtle: When this creature dies, look at the top six cards of your library. You may reveal a land or legendary Turtle card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEFINITELY_NOT_A_TURTLE, "Definitely Not a Turtle", "{3}", &["Mutant", "Ninja", "Turtle"], 3, 2)
        .with_ability(
            Ability::when_dies(Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(6),
                filter: ObjectFilter::card_in_library().any_of(vec![
                    ObjectFilter::card_in_library().with_type(CardType::Land),
                    ObjectFilter::card_in_library()
                        .supertype(Supertype::Legendary)
                        .subtype("Turtle"),
                ]),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            })
            .with_text("When this creature dies, look at the top six cards of your library. You may reveal a land or legendary Turtle card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
        )
}
