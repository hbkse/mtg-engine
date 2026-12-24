use crate::helpers::nonland_permanent;
use crate::ids::SUDDEN_SETBACK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Sudden Setback: The owner of target spell or nonland permanent puts it on their choice of the top or bottom of their library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUDDEN_SETBACK, "Sudden Setback", "{2}{U}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::in_zone(FilterZone::Any)
                .any_of(vec![ObjectFilter::spell(), nonland_permanent()]),
        )],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::OwnerChooses,
        },
    )
}
