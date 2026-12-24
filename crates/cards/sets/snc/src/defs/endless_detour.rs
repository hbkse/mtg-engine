use crate::helpers::*;
use crate::ids::ENDLESS_DETOUR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Endless Detour: The owner of target spell, nonland permanent, or card in a graveyard puts it on their choice of the top or bottom of their library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ENDLESS_DETOUR, "Endless Detour", "{G}{W}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                ObjectFilter::spell(),
                nonland_permanent(),
                ObjectFilter::card_in_graveyard(),
            ]),
        )],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::OwnerChooses,
        },
    )
}
