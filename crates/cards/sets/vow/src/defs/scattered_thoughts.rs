use crate::ids::SCATTERED_THOUGHTS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Scattered Thoughts: Look at the top four cards of your library. Put two of those cards into your hand and the rest into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCATTERED_THOUGHTS, "Scattered Thoughts", "{3}{U}").spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(4),
            filter: ObjectFilter::card_in_library(),
            min: 2,
            max: 2,
            destination: CardDestination::Hand,
            rest: RestDestination::Graveyard,
            together: vec![],
        },
    )
}
