use crate::ids::UNCOVERED_CLUES;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Uncovered Clues: Look at the top four cards of your library. You may reveal up to two instant and/or sorcery cards from among them and put the revealed cards into your hand. Put the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNCOVERED_CLUES, "Uncovered Clues", "{2}{U}").spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(4),
            filter: ObjectFilter::card_in_library()
                .with_type(CardType::Instant)
                .with_type(CardType::Sorcery),
            min: 0,
            max: 2,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryAnyOrder,
            together: vec![],
        },
    )
}
