use crate::ids::BURY_IN_BOOKS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Bury in Books: This spell costs {2} less to cast if it targets an attacking creature.
// Put target creature into its owner's library second from the top.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BURY_IN_BOOKS, "Bury in Books", "{4}{U}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::in_zone(FilterZone::Any).attacking(),
            }),
        })
        .spell(
            vec![TargetSpec::creature()],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::NthFromTop(2),
            },
        )
}
