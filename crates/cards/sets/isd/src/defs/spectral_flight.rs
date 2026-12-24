use crate::ids::SPECTRAL_FLIGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Spectral Flight: Enchant creature
// Enchanted creature gets +2/+2 and has flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SPECTRAL_FLIGHT,
        "Spectral Flight",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
}
