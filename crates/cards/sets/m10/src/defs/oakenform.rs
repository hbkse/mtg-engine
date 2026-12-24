use crate::ids::OAKENFORM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Oakenform: Enchant creature
// Enchanted creature gets +3/+3.
pub fn card() -> CardDefinition {
    CardDefinition::aura(OAKENFORM, "Oakenform", "{2}{G}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
}
