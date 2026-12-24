use crate::helpers::*;
use crate::ids::RONAS_VORTEX;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ControllerFilter, Predicate, TargetSpec};

// Rona's Vortex: Kicker {2}{B} (You may pay an additional {2}{B} as you cast this spell.)
// Return target creature or planeswalker you don't control to its owner's hand. If this spell was kicked, put that permanent on the bottom of its owner's library instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RONAS_VORTEX, "Rona's Vortex", "{U}")
        .with_ability(Ability::kicker("{2}{B}"))
        .spell(
            vec![TargetSpec::object(
                creature_or_planeswalker().with(!Predicate::Controller(ControllerFilter::You)),
            )],
            Effect::if_else(
                Condition::Kicked,
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Bottom,
                },
                Effect::ReturnToHand(Objects::Target(0)),
            ),
        )
}
