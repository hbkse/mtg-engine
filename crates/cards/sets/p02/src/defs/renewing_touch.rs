use crate::helpers::*;
use crate::ids::RENEWING_TOUCH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Renewing Touch: Shuffle any number of target creature cards from your graveyard into your library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RENEWING_TOUCH, "Renewing Touch", "{G}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard()).any_number()],
        Effect::PutIntoLibrary {
            what: Objects::EachTarget,
            position: LibraryPosition::Shuffled,
        },
    )
}
