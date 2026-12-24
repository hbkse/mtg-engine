use crate::helpers::*;
use crate::ids::VOID_STALKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Void Stalker: {2}{U}, {T}: Put this creature and target creature on top of their owners' libraries, then those players shuffle their libraries.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOID_STALKER,
        "Void Stalker",
        "{1}{U}",
        &["Elemental"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}"), Cost::Tap],
            vec![TargetSpec::creature()],
            // "This creature" only while it's still on the battlefield
            // (rule 400.7); each owner's library is shuffled (701.24a).
            Effect::PutIntoLibrary {
                what: Objects::Matching(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    ObjectFilter::creature().with(Predicate::IsTarget(0)),
                ])),
                position: LibraryPosition::Shuffled,
            },
        )
        .with_text("{2}{U}, {T}: Put this creature and target creature on top of their owners' libraries, then those players shuffle their libraries."),
    )
}
