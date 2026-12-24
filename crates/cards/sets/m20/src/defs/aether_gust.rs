use crate::ids::AETHER_GUST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Aether Gust: Choose target spell or permanent that's red or green. Its owner puts it on their choice of the top or bottom of their library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AETHER_GUST, "Aether Gust", "{1}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::in_zone(FilterZone::Any)
                .any_of(vec![ObjectFilter::spell(), ObjectFilter::permanent()])
                .color(Color::Red)
                .color(Color::Green),
        )],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::OwnerChooses,
        },
    )
}
