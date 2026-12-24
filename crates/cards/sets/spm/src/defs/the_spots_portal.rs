use crate::helpers::*;
use crate::ids::THE_SPOTS_PORTAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Spot's Portal: Put target creature on the bottom of its owner's library. You lose 2 life unless you control a Villain.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THE_SPOTS_PORTAL, "The Spot's Portal", "{2}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Bottom,
            },
            Effect::when(
                Condition::Not(Box::new(control_at_least(
                    ObjectFilter::permanent().subtype("Villain"),
                    1,
                ))),
                lose(2, PlayerRef::Controller),
            ),
        ]),
    )
}
