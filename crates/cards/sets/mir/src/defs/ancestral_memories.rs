use crate::ids::ANCESTRAL_MEMORIES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Ancestral Memories: Look at the top seven cards of your library. Put two of them into your hand and the rest into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ANCESTRAL_MEMORIES, "Ancestral Memories", "{2}{U}{U}{U}").spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(7),
            filter: ObjectFilter::card_in_library(),
            min: 2,
            max: 2,
            destination: CardDestination::Hand,
            rest: RestDestination::Graveyard,
            together: vec![],
        },
    )
}
