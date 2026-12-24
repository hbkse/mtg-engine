use crate::helpers::*;
use crate::ids::GRIM_TUTOR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Grim Tutor: Search your library for a card, put that card into your hand, then shuffle. You lose 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GRIM_TUTOR, "Grim Tutor", "{1}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Library,
                filter: ObjectFilter::card_in_library(),
                // Rule 701.23d: a search for just "a card" must find one if
                // the library has any.
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            },
            lose(3, PlayerRef::Controller),
        ]),
    )
}
