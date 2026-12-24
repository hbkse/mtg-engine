use crate::ids::BOAR_UMBRA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Boar Umbra: Enchant creature
// Enchanted creature gets +3/+3.
// Umbra armor (If enchanted creature would be destroyed, instead remove all damage from it and destroy this Aura.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(BOAR_UMBRA, "Boar Umbra", "{2}{G}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
        .with_ability(Ability::umbra_armor())
}
