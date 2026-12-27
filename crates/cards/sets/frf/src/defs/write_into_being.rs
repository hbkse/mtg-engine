use crate::ids::WRITE_INTO_BEING;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mechanics::face_down::FaceDown;
use mtg_engine_core::target::*;

// Write into Being: Look at the top two cards of your library. Manifest one of those cards, then put the other on the top or bottom of your library. (To manifest a card, put it onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WRITE_INTO_BEING, "Write into Being", "{2}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(2),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::BattlefieldFaceDown(FaceDown::Manifest),
                rest: RestDestination::Stay,
                together: vec![],
            },
            // The other card stays on top, or goes to the bottom.
            Effect::ChoiceOf(vec![
                Effect::seq(vec![]).worded("Top of your library"),
                Effect::PutIntoLibrary {
                    what: Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(1)),
                    },
                    position: LibraryPosition::Bottom,
                }
                .worded("Bottom of your library"),
            ]),
        ]),
    )
}
