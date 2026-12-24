use crate::helpers::*;
use crate::ids::MIRAGE_MOCKERY;
use mtg_engine_core::ability::{Ability, CopyExceptions};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Mirage Mockery: Choose one —
// • Create a token that's a copy of target artifact creature you control.
// • Create a token that's a copy of target nonartifact creature you control.
// Entwine {2}{U} (Choose both if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    let copy_of = |target: ObjectFilter| {
        (
            vec![TargetSpec::object(target.you_control())],
            token_copy(Objects::Target(0), CopyExceptions::default()),
        )
    };
    CardDefinition::sorcery(MIRAGE_MOCKERY, "Mirage Mockery", "{2}{U}")
        .with_ability(Ability::entwine("{2}{U}"))
        .modal(vec![
            copy_of(ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact]))),
            copy_of(ObjectFilter::creature().not_type(CardType::Artifact)),
        ])
}
