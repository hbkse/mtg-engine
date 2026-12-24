use crate::ids::ARCANE_FLIGHT;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Arcane Flight: Enchant creature
// Enchanted creature gets +1/+1 and has flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ARCANE_FLIGHT,
        "Arcane Flight",
        "{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
}
