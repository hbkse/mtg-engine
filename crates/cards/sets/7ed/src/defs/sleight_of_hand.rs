use crate::ids::SLEIGHT_OF_HAND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Sleight of Hand: Look at the top two cards of your library. Put one of them into your hand and the other on the bottom of your library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SLEIGHT_OF_HAND, "Sleight of Hand", "{U}").spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(2),
            filter: ObjectFilter::card_in_library(),
            min: 1,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryAnyOrder,
            together: vec![],
        },
    )
}
