use crate::ids::NATURAL_SELECTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Natural Selection: Look at the top three cards of target player's library, then put them back in any order. You may have that player shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NATURAL_SELECTION, "Natural Selection", "{G}").spell(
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
        ]),
    )
}
