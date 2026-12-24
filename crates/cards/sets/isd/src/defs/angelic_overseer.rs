use crate::helpers::*;
use crate::ids::ANGELIC_OVERSEER;
use mtg_engine_core::ability::Keyword as K;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Angelic Overseer: Flying
// As long as you control a Human, this creature has hexproof and indestructible.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGELIC_OVERSEER,
        "Angelic Overseer",
        "{3}{W}{W}",
        &["Angel"],
        5,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::as_long_as(
        you_control_one(ObjectFilter::permanent().subtype("Human")),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(K::Hexproof)),
        },
    ))
    .with_ability(Ability::as_long_as(
        you_control_one(ObjectFilter::permanent().subtype("Human")),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(K::Indestructible)),
        },
    ))
}
