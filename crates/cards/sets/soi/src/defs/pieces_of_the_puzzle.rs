use crate::ids::PIECES_OF_THE_PUZZLE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Pieces of the Puzzle: Reveal the top five cards of your library. Put up to two instant and/or sorcery cards from among them into your hand and the rest into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PIECES_OF_THE_PUZZLE, "Pieces of the Puzzle", "{2}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::reveal_top(Amount::Fixed(5)),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library()
                    .any_type(&[CardType::Instant, CardType::Sorcery]),
                min: 0,
                max: 2,
                destination: CardDestination::Hand,
                rest: RestDestination::Graveyard,
                together: vec![],
            },
        ]),
    )
}
