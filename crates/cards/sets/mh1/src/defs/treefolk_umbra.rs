use crate::ids::TREEFOLK_UMBRA;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Treefolk Umbra: Enchant creature
// Enchanted creature gets +0/+2 and assigns combat damage equal to its toughness rather than its power.
// Umbra armor (If enchanted creature would be destroyed, instead remove all damage from it and destroy this Aura.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TREEFOLK_UMBRA,
        "Treefolk Umbra",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 2))
    .with_ability(Ability::Static(
        StaticAbility::AssignCombatDamageByToughness {
            filter: ObjectFilter::attached(),
        },
    ))
    .with_ability(Ability::umbra_armor())
}
