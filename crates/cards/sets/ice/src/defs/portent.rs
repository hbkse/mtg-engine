use crate::ids::PORTENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Portent: Look at the top three cards of target player's library, then put them back in any order. You may have that player shuffle.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PORTENT, "Portent", "{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::TopOfLibrary {
                    of: PlayerRef::Target(0),
                    count: Box::new(Amount::Fixed(3)),
                },
                position: LibraryPosition::TopInAnyOrder,
            },
            Effect::Optional {
                effect: Box::new(Effect::Shuffle {
                    player: PlayerRef::Target(0),
                }),
            },
            Effect::Delayed {
                at: DelayedAt::NextUpkeep,
                effect: Box::new(Effect::draw(1)),
                targets: vec![],
                this_turn: false,
            },
        ]),
    )
}
