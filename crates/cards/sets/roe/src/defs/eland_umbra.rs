use crate::ids::ELAND_UMBRA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Eland Umbra: Enchant creature
// Enchanted creature gets +0/+4.
// Umbra armor (If enchanted creature would be destroyed, instead remove all damage from it and destroy this Aura.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ELAND_UMBRA,
        "Eland Umbra",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 4))
    .with_ability(Ability::umbra_armor())
}
