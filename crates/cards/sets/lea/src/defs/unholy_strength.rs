use crate::ids::UNHOLY_STRENGTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Unholy Strength: Enchant creature
// Enchanted creature gets +2/+1.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        UNHOLY_STRENGTH,
        "Unholy Strength",
        "{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
}
