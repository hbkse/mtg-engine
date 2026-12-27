use crate::ids::SWEEP_AWAY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sweep Away: Return target creature to its owner's hand. If that creature is attacking, you may put it on top of its owner's library instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SWEEP_AWAY, "Sweep Away", "{2}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::if_else(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::creature().attacking(),
            },
            Effect::ChoiceOf(vec![
                Effect::ReturnToHand(Objects::Target(0)).worded("Return it to its owner's hand"),
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Top,
                }
                .worded("Put it on top of its owner's library"),
            ]),
            Effect::ReturnToHand(Objects::Target(0)),
        ),
    )
}
