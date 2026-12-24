use crate::ids::BUOYANCY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Buoyancy: Flash
// Enchant creature
// Enchanted creature has flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(BUOYANCY, "Buoyancy", "{1}{U}", ObjectFilter::creature())
        .with_keywords(&[Keyword::Flash])
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
}
