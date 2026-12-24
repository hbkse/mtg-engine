use crate::ids::GLIMPSE_THE_FUTURE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Glimpse the Future: Look at the top three cards of your library. Put one of them into your hand and the rest into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GLIMPSE_THE_FUTURE, "Glimpse the Future", "{2}{U}").spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(3),
            filter: ObjectFilter::card_in_library(),
            min: 1,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::Graveyard,
            together: vec![],
        },
    )
}
