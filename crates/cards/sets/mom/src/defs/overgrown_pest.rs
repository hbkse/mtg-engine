use crate::ids::OVERGROWN_PEST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Overgrown Pest: When this creature enters, look at the top five cards of your library. You may reveal a land or double-faced card from among them and put that card into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OVERGROWN_PEST, "Overgrown Pest", "{2}{G}", &["Pest"], 2, 2)
        .with_ability(
            Ability::when_enters(Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                // Rule 712.1: a modal double-faced card counts (ruling).
                filter: ObjectFilter::card_in_library().any_of(vec![
                    ObjectFilter::card_in_library().with_type(CardType::Land),
                    ObjectFilter::card_in_library().double_faced(),
                ]),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            })
            .with_text("When this creature enters, look at the top five cards of your library. You may reveal a land or double-faced card from among them and put that card into your hand. Put the rest on the bottom of your library in a random order."),
        )
}
