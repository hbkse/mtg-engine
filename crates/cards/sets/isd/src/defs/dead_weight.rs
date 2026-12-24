use crate::ids::DEAD_WEIGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Dead Weight: Enchant creature
// Enchanted creature gets -2/-2.
pub fn card() -> CardDefinition {
    CardDefinition::aura(DEAD_WEIGHT, "Dead Weight", "{B}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), -2, -2))
}
