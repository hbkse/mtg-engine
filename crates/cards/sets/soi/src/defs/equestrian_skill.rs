use crate::helpers::*;
use crate::ids::EQUESTRIAN_SKILL;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Equestrian Skill: Enchant creature
// Enchanted creature gets +3/+3.
// As long as enchanted creature is a Human, it has trample.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        EQUESTRIAN_SKILL,
        "Equestrian Skill",
        "{3}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    .with_ability(Ability::as_long_as(
        one_exists(ObjectFilter::attached().subtype("Human")),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Keyword::Trample)),
        },
    ))
}
