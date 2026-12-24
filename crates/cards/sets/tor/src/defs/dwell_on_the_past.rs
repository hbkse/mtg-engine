use crate::ids::DWELL_ON_THE_PAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Dwell on the Past: Target player shuffles up to four target cards from their graveyard into their library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DWELL_ON_THE_PAST, "Dwell on the Past", "{G}").spell(
        vec![
            TargetSpec::player(),
            TargetSpec::object(
                ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::TargetPlayer(0)),
            )
            .up_to(Amount::Fixed(4)),
        ],
        Effect::PutIntoLibrary {
            what: Objects::EachTarget,
            position: LibraryPosition::Shuffled,
        },
    )
}
