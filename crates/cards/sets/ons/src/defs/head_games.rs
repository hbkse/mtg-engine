use crate::ids::HEAD_GAMES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec, Together};

// Head Games: Target opponent puts the cards from their hand on top of their library. Search that player's library for that many cards. The player puts those cards into their hand, then shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HEAD_GAMES, "Head Games", "{3}{B}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            // The order they go on top can't matter: the searcher sees the
            // whole library and it's shuffled afterwards.
            Effect::PutIntoLibrary {
                what: Objects::Matching(ObjectFilter::card_in_hand().controlled_by_target(0)),
                position: LibraryPosition::Top,
            }
            .named("put away"),
            // Rules 107.3 / 608.2h: exactly that many cards, any cards
            // (701.23d: no stated quality, so they must be found).
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::LibraryOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_library(),
                min: u32::MAX,
                max: u32::MAX,
                destination: CardDestination::Hand,
                rest: RestDestination::ShuffleLibrary,
                together: vec![Together::AtMost(Amount::named("put away"))],
            },
        ]),
    )
}
