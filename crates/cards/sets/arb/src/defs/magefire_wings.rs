use crate::ids::MAGEFIRE_WINGS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Magefire Wings: Enchant creature
// Enchanted creature gets +2/+0 and has flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MAGEFIRE_WINGS, "Magefire Wings", "{U}{R}")
        .with_subtypes(&["Aura"])
        .with_ability(Ability::Enchant(ObjectFilter::creature()))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
}
