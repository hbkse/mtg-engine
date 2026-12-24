use crate::ids::CLEAR_THE_MIND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Clear the Mind: Target player shuffles their graveyard into their library.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CLEAR_THE_MIND, "Clear the Mind", "{2}{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            // The target player shuffles (their own library, even with an
            // empty graveyard).
            Effect::ForEachPlayer {
                players: PlayerRef::Target(0),
                effect: Box::new(Effect::PutIntoLibrary {
                    what: Objects::Matching(
                        ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ThatPlayer),
                    ),
                    position: LibraryPosition::Shuffled,
                }),
            },
            Effect::draw(1),
        ]),
    )
}
