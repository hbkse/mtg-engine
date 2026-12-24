use crate::helpers::*;
use crate::ids::PREDATORS_GAMBIT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Predator's Gambit: Enchant creature
// Enchanted creature gets +2/+1.
// Enchanted creature has intimidate as long as its controller controls no other creatures. (It can't be blocked except by artifact creatures and/or creatures that share a color with it.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PREDATORS_GAMBIT,
        "Predator's Gambit",
        "{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(one_exists(
            ObjectFilter::creature()
                .controlled_by_controller_of_attached()
                .except(ObjectFilter::attached()),
        ))),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Keyword::Intimidate)),
        },
    ))
}
