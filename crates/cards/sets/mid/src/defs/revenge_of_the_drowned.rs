use crate::helpers::*;
use crate::ids::REVENGE_OF_THE_DROWNED;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Revenge of the Drowned: Target creature's owner puts it on their choice of the top or bottom of their library. You create a 2/2 black Zombie creature token with decayed. (It can't block. When it attacks, sacrifice it at end of combat.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(REVENGE_OF_THE_DROWNED, "Revenge of the Drowned", "{3}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::OwnerChooses,
            },
            Effect::create_tokens(token("mid", token_ids::ZOMBIE_2_2_BLACK_DECAYED), 1),
        ]),
    )
}
