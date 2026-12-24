use crate::ids::PLOW_UNDER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Plow Under: Put two target lands on top of their owners' libraries.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PLOW_UNDER, "Plow Under", "{3}{G}{G}").spell(
        vec![
            TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))
                .exactly(Amount::Fixed(2)),
        ],
        // Rule 401.4: two lands going on top of one library are arranged by
        // their owner.
        Effect::PutIntoLibrary {
            what: Objects::EachTarget,
            position: LibraryPosition::TopArrangedByOwner,
        },
    )
}
