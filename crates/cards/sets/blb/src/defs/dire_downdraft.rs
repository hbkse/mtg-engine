use crate::ids::DIRE_DOWNDRAFT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dire Downdraft: This spell costs {1} less to cast if it targets an attacking or tapped creature.
// Target creature's owner puts it on their choice of the top or bottom of their library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DIRE_DOWNDRAFT, "Dire Downdraft", "{3}{U}")
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::creature().any_of(vec![
                    ObjectFilter::creature().attacking(),
                    ObjectFilter::creature().tapped(true),
                ]),
            }),
        })
        .spell(
            vec![TargetSpec::creature()],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::OwnerChooses,
            },
        )
}
