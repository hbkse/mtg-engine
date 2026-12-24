use crate::ids::TORMENT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Torment: Enchant creature
// Enchanted creature gets -3/-0.
pub fn card() -> CardDefinition {
    CardDefinition::aura(TORMENT, "Torment", "{1}{B}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), -3, -0))
}
