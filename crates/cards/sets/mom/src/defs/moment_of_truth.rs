use crate::ids::MOMENT_OF_TRUTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Moment of Truth: Look at the top three cards of your library. Put one of those cards into your hand, one into your graveyard, and one on the bottom of your library.
pub fn card() -> CardDefinition {
    let choose_one =
        |count: u32, destination: CardDestination, rest: RestDestination| Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(count),
            filter: ObjectFilter::card_in_library(),
            min: 1,
            max: 1,
            destination,
            rest,
            together: vec![],
        };
    CardDefinition::instant(MOMENT_OF_TRUTH, "Moment of Truth", "{1}{U}").spell(
        vec![],
        Effect::seq(vec![
            // The other cards stay on top for the next choice.
            choose_one(3, CardDestination::Hand, RestDestination::Stay),
            // What's left of the three goes on the bottom: with one card
            // left, its order is no choice.
            choose_one(
                2,
                CardDestination::Graveyard,
                RestDestination::BottomOfLibraryRandomOrder,
            ),
        ]),
    )
}
