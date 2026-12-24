use crate::helpers::*;
use crate::ids::TEZZERETS_STRIDER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::target::ObjectFilter;

// Tezzeret's Strider: As long as you control a Tezzeret planeswalker, this creature has menace. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEZZERETS_STRIDER,
        "Tezzeret's Strider",
        "{3}",
        &["Golem"],
        3,
        1,
    )
    .also_type(Artifact)
    .with_ability(self_static(
        you_control_one(planeswalker().subtype("Tezzeret").you_control()),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Menace)),
        },
    ))
}
