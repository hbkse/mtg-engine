use crate::ids::NIMBUS_WINGS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Nimbus Wings: Enchant creature
// Enchanted creature gets +1/+2 and has flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        NIMBUS_WINGS,
        "Nimbus Wings",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
}
