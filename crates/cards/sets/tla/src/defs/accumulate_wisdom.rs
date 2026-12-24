use crate::helpers::lessons;
use crate::ids::ACCUMULATE_WISDOM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Accumulate Wisdom: Look at the top three cards of your library. Put one of those cards into your hand and the rest on the bottom of your library in any order. Put each of those cards into your hand instead if there are three or more Lesson cards in your graveyard.
pub fn card() -> CardDefinition {
    let take = |n: u32| Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from: CardSource::TopOfLibrary(3),
        filter: ObjectFilter::card_in_library(),
        min: n,
        max: n,
        destination: CardDestination::Hand,
        rest: RestDestination::Stay,
        together: vec![],
    };
    CardDefinition::instant(ACCUMULATE_WISDOM, "Accumulate Wisdom", "{1}{U}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![],
            Effect::if_else(
                lessons(3),
                take(3),
                Effect::seq(vec![
                    take(1),
                    Effect::PutIntoLibrary {
                        what: Objects::TopOfLibrary {
                            of: PlayerRef::Controller,
                            count: Box::new(Amount::Fixed(2)),
                        },
                        position: LibraryPosition::BottomInAnyOrder,
                    },
                ]),
            ),
        )
}
