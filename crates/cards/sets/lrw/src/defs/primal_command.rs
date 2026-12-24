use crate::ids::PRIMAL_COMMAND;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Primal Command: Choose two —
// • Target player gains 7 life.
// • Put target noncreature permanent on top of its owner's library.
// • Target player shuffles their graveyard into their library.
// • Search your library for a creature card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PRIMAL_COMMAND, "Primal Command", "{3}{G}{G}").modal_choose(
        2,
        false,
        vec![
            (
                vec![TargetSpec::player()],
                Effect::GainLife {
                    player: PlayerRef::Target(0),
                    amount: mtg_engine_core::effect::Amount::Fixed(7),
                },
            ),
            (
                vec![TargetSpec::object(
                    ObjectFilter::permanent().not_type(CardType::Creature),
                )],
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Top,
                },
            ),
            (
                vec![TargetSpec::player()],
                Effect::PutIntoLibrary {
                    what: Objects::Matching(
                        ObjectFilter::card_in_graveyard().controlled_by_target(0),
                    ),
                    position: LibraryPosition::Shuffled,
                },
            ),
            (
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library().with_type(CardType::Creature),
                    1,
                    CardDestination::Hand,
                ),
            ),
        ],
    )
}
