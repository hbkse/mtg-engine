use crate::ids::MAMMOTH_UMBRA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Mammoth Umbra: Enchant creature
// Enchanted creature gets +3/+3 and has vigilance.
// Umbra armor (If enchanted creature would be destroyed, instead remove all damage from it and destroy this Aura.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MAMMOTH_UMBRA,
        "Mammoth Umbra",
        "{4}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
    .with_ability(Ability::umbra_armor())
}
