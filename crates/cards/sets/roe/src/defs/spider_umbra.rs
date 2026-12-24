use crate::ids::SPIDER_UMBRA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Spider Umbra: Enchant creature
// Enchanted creature gets +1/+1 and has reach. (It can block creatures with flying.)
// Umbra armor (If enchanted creature would be destroyed, instead remove all damage from it and destroy this Aura.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SPIDER_UMBRA,
        "Spider Umbra",
        "{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Reach))
    .with_ability(Ability::umbra_armor())
}
