use crate::ids::HIDE_IN_PLAIN_SIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::mechanics::face_down::FaceDown;
use mtg_engine_core::target::ObjectFilter;

// Hide in Plain Sight: Look at the top five cards of your library, cloak two of them, and put the rest on the bottom of your library in a random order. (To cloak a card, put it onto the battlefield face down as a 2/2 creature with ward {2}. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HIDE_IN_PLAIN_SIGHT, "Hide in Plain Sight", "{3}{G}").spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(5),
            filter: ObjectFilter::card_in_library(),
            min: 2,
            max: 2,
            destination: CardDestination::BattlefieldFaceDown(FaceDown::Cloak),
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![],
        },
    )
}
