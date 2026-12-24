use crate::ids::SHIMMER_OF_POSSIBILITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Shimmer of Possibility: Look at the top four cards of your library. Put one of them into your hand and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHIMMER_OF_POSSIBILITY, "Shimmer of Possibility", "{1}{U}").spell(
        vec![],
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
    )
}
