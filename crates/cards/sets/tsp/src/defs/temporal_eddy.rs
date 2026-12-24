use crate::ids::TEMPORAL_EDDY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Temporal Eddy: Put target creature or land on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TEMPORAL_EDDY, "Temporal Eddy", "{2}{U}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Land]),
        )],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::Top,
        },
    )
}
