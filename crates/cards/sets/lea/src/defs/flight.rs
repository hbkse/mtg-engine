use crate::ids::FLIGHT;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Flight: Enchant creature
// Enchanted creature has flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(FLIGHT, "Flight", "{U}", ObjectFilter::creature())
        .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
}
