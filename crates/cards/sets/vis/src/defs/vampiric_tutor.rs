use crate::helpers::*;
use crate::ids::VAMPIRIC_TUTOR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Vampiric Tutor: Search your library for a card, then shuffle and put that card on top. You lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VAMPIRIC_TUTOR, "Vampiric Tutor", "{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Library,
                filter: ObjectFilter::card_in_library(),
                // Rule 701.23d: a search for just "a card" must find one
                // if the library has any.
                min: 1,
                max: 1,
                destination: CardDestination::TopOfLibrary,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            },
            lose(2, PlayerRef::Controller),
        ]),
    )
}
