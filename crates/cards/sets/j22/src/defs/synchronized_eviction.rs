use crate::helpers::*;
use crate::ids::SYNCHRONIZED_EVICTION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Synchronized Eviction: This spell costs {2} less to cast if you control at least two creatures that share a creature type.
// Put target nonland permanent into its owner's library second from the top.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SYNCHRONIZED_EVICTION, "Synchronized Eviction", "{4}{U}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control()),
                    what: Aggregate::GreatestNumberSharingACreatureType,
                },
                n: 2,
            }),
        })
        .spell(
            vec![TargetSpec::object(nonland_permanent())],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::NthFromTop(2),
            },
        )
}
