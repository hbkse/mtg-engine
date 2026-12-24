use crate::ids::PIN_TO_THE_EARTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Pin to the Earth: Enchant creature
// Enchanted creature gets -6/-0.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PIN_TO_THE_EARTH,
        "Pin to the Earth",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), -6, 0))
}
