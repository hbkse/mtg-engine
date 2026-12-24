use crate::ids::DEPLOY_THE_GATEWATCH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Deploy the Gatewatch: Look at the top seven cards of your library. Put up to two planeswalker cards from among them onto the battlefield. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEPLOY_THE_GATEWATCH, "Deploy the Gatewatch", "{4}{W}{W}").spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(7),
            filter: ObjectFilter::card_in_library().with_type(CardType::Planeswalker),
            min: 0,
            max: 2,
            destination: CardDestination::Battlefield,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![],
        },
    )
}
