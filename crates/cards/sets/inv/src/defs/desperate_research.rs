use crate::ids::DESPERATE_RESEARCH;
use mtg_engine_core::ability::EnterChoiceKind;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Desperate Research: Choose a card name other than a basic land card name. Reveal the top seven cards of your library and put all of them with that name into your hand. Exile the rest.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DESPERATE_RESEARCH, "Desperate Research", "{1}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCardName(EnterChoiceKind::NotBasicLandCardName),
            Effect::Reveal(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(7)),
            }),
            // "All of them": no choice, so every one is taken.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(7),
                filter: ObjectFilter::card_in_library().chosen_name(),
                min: u32::MAX,
                max: u32::MAX,
                destination: CardDestination::Hand,
                rest: RestDestination::Exile,
                together: vec![],
            },
        ]),
    )
}
