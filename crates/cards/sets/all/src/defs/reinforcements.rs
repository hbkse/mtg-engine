use crate::helpers::*;
use crate::ids::REINFORCEMENTS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Reinforcements: Put up to three target creature cards from your graveyard on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REINFORCEMENTS, "Reinforcements", "{W}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard()).up_to(Amount::Fixed(3))],
        Effect::PutIntoLibrary {
            what: Objects::EachTarget,
            position: LibraryPosition::TopInAnyOrder,
        },
    )
}
