use crate::ids::MIRES_GRASP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Mire's Grasp: Enchant creature
// Enchanted creature gets -3/-3.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MIRES_GRASP,
        "Mire's Grasp",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), -3, -3))
}
