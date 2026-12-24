use crate::ids::ANCHOR_TO_THE_AETHER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Anchor to the Aether: Put target creature on top of its owner's library. Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ANCHOR_TO_THE_AETHER, "Anchor to the Aether", "{2}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
            Effect::scry(1),
        ]),
    )
}
