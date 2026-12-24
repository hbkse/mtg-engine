use crate::helpers::*;
use crate::ids::SQUIRREL_MOB;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Squirrel Mob: This creature gets +1/+1 for each other Squirrel on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SQUIRREL_MOB,
        "Squirrel Mob",
        "{1}{G}{G}",
        &["Squirrel"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: count(ObjectFilter::permanent().subtype("Squirrel").other()),
        toughness: count(ObjectFilter::permanent().subtype("Squirrel").other()),
    }))
}
