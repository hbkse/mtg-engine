use crate::ids::REDIRECT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Redirect: You may choose new targets for target spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REDIRECT, "Redirect", "{U}{U}").spell(
        vec![TargetSpec::spell()],
        // Rule 115.7d: any number of its targets may change.
        Effect::ChangeAnyTargetsOfTarget {
            target: Objects::Target(0),
        },
    )
}
