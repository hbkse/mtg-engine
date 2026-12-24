use crate::ids::SENSORY_DEPRIVATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sensory Deprivation: Enchant creature
// Enchanted creature gets -3/-0.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SENSORY_DEPRIVATION,
        "Sensory Deprivation",
        "{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), -3, 0))
}
