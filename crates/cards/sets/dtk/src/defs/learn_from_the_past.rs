use crate::ids::LEARN_FROM_THE_PAST;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Learn from the Past: Target player shuffles their graveyard into their library.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LEARN_FROM_THE_PAST, "Learn from the Past", "{3}{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::Matching(
                    ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::TargetPlayer(0)),
                ),
                position: LibraryPosition::Shuffled,
            },
            Effect::draw(1),
        ]),
    )
}
