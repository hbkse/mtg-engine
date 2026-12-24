use crate::helpers::*;
use crate::ids::RETURN_TO_THE_SEWERS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Return to the Sewers: Target creature's owner puts it on their choice of the top or bottom of their library. You create a Mutagen token. (It's an artifact with "{1}, {T}, Sacrifice this token: Put a +1/+1 counter on target creature. Activate only as a sorcery.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(RETURN_TO_THE_SEWERS, "Return to the Sewers", "{3}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::OwnerChooses,
            },
            Effect::create_tokens(token("tmt", token_ids::MUTAGEN), 1),
        ]),
    )
}
