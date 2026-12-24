use crate::helpers::*;
use crate::ids::BRAVADO;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Bravado: Enchant creature
// Enchanted creature gets +1/+1 for each other creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::aura(BRAVADO, "Bravado", "{1}{R}", ObjectFilter::creature()).with_ability(
        Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: count(creatures_you_control().except(ObjectFilter::attached())),
            toughness: count(creatures_you_control().except(ObjectFilter::attached())),
        }),
    )
}
