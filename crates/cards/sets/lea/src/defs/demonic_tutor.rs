use crate::ids::DEMONIC_TUTOR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Demonic Tutor: Search your library for a card, put that card into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEMONIC_TUTOR, "Demonic Tutor", "{1}{B}").spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: mtg_engine_core::effect::CardSource::Library,
            filter: ObjectFilter::card_in_library(),
            // Rule 701.23d: a search for just "a card" must find one if
            // the library has any.
            min: 1,
            max: 1,
            destination: mtg_engine_core::effect::CardDestination::Hand,
            rest: mtg_engine_core::effect::RestDestination::ShuffleLibrary,
            together: vec![],
        },
    )
}
