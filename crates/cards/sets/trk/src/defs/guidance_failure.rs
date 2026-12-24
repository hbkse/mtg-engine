use crate::ids::GUIDANCE_FAILURE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Guidance Failure: This spell costs {1} less to cast if it targets an attacking creature.
// Target creature or Spacecraft's owner puts it on their choice of the top or bottom of their library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GUIDANCE_FAILURE, "Guidance Failure", "{3}{U}")
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::creature().attacking(),
            }),
        })
        .spell(
            vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::creature(),
                ObjectFilter::permanent().subtype("Spacecraft"),
            ]))],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::OwnerChooses,
            },
        )
}
