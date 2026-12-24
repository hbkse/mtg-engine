use crate::ids::SEE_THE_TRUTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// See the Truth: Look at the top three cards of your library. Put one of those cards into your hand and the rest on the bottom of your library in any order. If this spell was cast from anywhere other than your hand, put each of those cards into your hand instead.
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
    CardDefinition::sorcery(SEE_THE_TRUTH, "See the Truth", "{1}{U}").spell(
        vec![],
        Effect::if_else(
            Condition::All(vec![
                Condition::WasCast,
                Condition::Not(Box::new(Condition::CastFromHand)),
            ]),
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
