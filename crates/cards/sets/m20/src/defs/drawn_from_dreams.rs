use crate::ids::DRAWN_FROM_DREAMS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Drawn from Dreams: Look at the top seven cards of your library. Put two of them into your hand and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DRAWN_FROM_DREAMS, "Drawn from Dreams", "{2}{U}{U}").spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(7),
            filter: ObjectFilter::card_in_library(),
            min: 2,
            max: 2,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![],
        },
    )
}
