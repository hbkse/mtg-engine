use crate::ids::SWAT_AWAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, TargetSpec};

// Swat Away: This spell costs {2} less to cast if a creature is attacking you.
// The owner of target spell or creature puts it on their choice of the top or bottom of their library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SWAT_AWAY, "Swat Away", "{2}{U}{U}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::creature().attacking_player(ControllerFilter::You),
                    ),
                    what: Aggregate::Count,
                },
                n: 1,
            }),
        })
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::in_zone(FilterZone::Any)
                    .any_of(vec![ObjectFilter::spell(), ObjectFilter::creature()]),
            )],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::OwnerChooses,
            },
        )
}
