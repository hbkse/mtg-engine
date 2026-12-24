use crate::ids::SERENE_REMEMBRANCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Serene Remembrance: Shuffle Serene Remembrance and up to three target cards from a single graveyard into their owners' libraries.
pub fn card() -> CardDefinition {
    let card = || TargetSpec::object(ObjectFilter::card_in_graveyard()).optional();
    CardDefinition::sorcery(SERENE_REMEMBRANCE, "Serene Remembrance", "{G}").spell(
        vec![card(), card().same_zone_as(0), card().same_zone_as(0)],
        // Rules 701.24a / 608.2n: the spell itself (as it resolves, on the
        // stack) and its targets, shuffled into their owners' libraries
        // together; the spell doesn't go to the graveyard after.
        Effect::PutIntoLibrary {
            what: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                ObjectFilter::in_zone(FilterZone::Any).this(),
                ObjectFilter::in_zone(FilterZone::Any).among_targets(),
            ])),
            position: LibraryPosition::Shuffled,
        },
    )
}
