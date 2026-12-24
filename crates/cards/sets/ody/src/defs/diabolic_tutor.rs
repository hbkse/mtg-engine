use crate::ids::DIABOLIC_TUTOR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Diabolic Tutor: Search your library for a card, put that card into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DIABOLIC_TUTOR, "Diabolic Tutor", "{2}{B}{B}").spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::Library,
            filter: ObjectFilter::card_in_library(),
            // Rule 701.23d: a search for just "a card" finds one if the
            // library has any.
            min: 1,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::ShuffleLibrary,
            together: vec![],
        },
    )
}
