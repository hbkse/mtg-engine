use crate::ids::SPIN_INTO_MYTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Spin into Myth: Put target creature on top of its owner's library, then fateseal 2. (To fateseal 2, look at the top two cards of an opponent's library, then put any number of them on the bottom of that player's library and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPIN_INTO_MYTH, "Spin into Myth", "{4}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
            Effect::fateseal(2),
        ]),
    )
}
