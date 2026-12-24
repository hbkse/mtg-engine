use crate::ids::TRICKSTERS_STRATAGEM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Trickster's Stratagem: The owner of target creature an opponent controls puts it into their library second from the top or on the bottom. Then up to one target creature you control connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRICKSTERS_STRATAGEM, "Trickster's Stratagem", "{3}{U}").spell(
        vec![
            TargetSpec::creature().opponent_controls(),
            TargetSpec::creature().you_control().optional(),
        ],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::OwnerChoosesNthFromTopOrBottom(2),
            },
            Effect::connive_objects(Objects::Target(1)),
        ]),
    )
}
