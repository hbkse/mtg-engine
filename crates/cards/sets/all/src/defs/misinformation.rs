use crate::ids::MISINFORMATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Misinformation: Put up to three target cards from an opponent's graveyard on top of their library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MISINFORMATION, "Misinformation", "{B}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::Opponent),
            )
            .up_to(Amount::Fixed(3)),
        ],
        Effect::PutIntoLibrary {
            what: Objects::EachTarget,
            position: LibraryPosition::TopInAnyOrder,
        },
    )
}
