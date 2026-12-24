use crate::helpers::*;
use crate::ids::WINGS_OF_HOPE;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Wings of Hope: Enchant creature
// Enchanted creature gets +1/+3 and has flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        WINGS_OF_HOPE,
        "Wings of Hope",
        "{W}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 3))
    .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
}
