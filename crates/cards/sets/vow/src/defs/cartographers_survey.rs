use crate::ids::CARTOGRAPHERS_SURVEY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Cartographer's Survey: Look at the top seven cards of your library. Put up to two land cards from among them onto the battlefield tapped. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CARTOGRAPHERS_SURVEY, "Cartographer's Survey", "{3}{G}").spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(7),
            filter: ObjectFilter::card_in_library().with_type(CardType::Land),
            min: 0,
            max: 2,
            destination: CardDestination::BattlefieldTapped,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![],
        },
    )
}
