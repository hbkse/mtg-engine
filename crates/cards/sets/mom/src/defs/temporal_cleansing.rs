use crate::helpers::*;
use crate::ids::TEMPORAL_CLEANSING;
use mtg_engine_core::ability::Keyword::Convoke;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Temporal Cleansing: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// The owner of target nonland permanent puts it into their library second from the top or on the bottom.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TEMPORAL_CLEANSING, "Temporal Cleansing", "{3}{U}")
        .with_keywords(&[Convoke])
        .spell(
            vec![TargetSpec::object(nonland_permanent())],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::OwnerChoosesNthFromTopOrBottom(2),
            },
        )
}
