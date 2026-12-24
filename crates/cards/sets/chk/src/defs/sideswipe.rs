use crate::ids::SIDESWIPE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sideswipe: You may change any targets of target Arcane spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SIDESWIPE, "Sideswipe", "{1}{R}").spell(
        vec![TargetSpec::object(ObjectFilter::spell().subtype("Arcane"))],
        Effect::ChangeAnyTargetsOfTarget {
            target: Objects::Target(0),
        },
    )
}
