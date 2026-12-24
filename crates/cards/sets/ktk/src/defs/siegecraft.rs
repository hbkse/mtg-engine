use crate::ids::SIEGECRAFT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Siegecraft: Enchant creature
// Enchanted creature gets +2/+4.
pub fn card() -> CardDefinition {
    CardDefinition::aura(SIEGECRAFT, "Siegecraft", "{3}{W}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 4))
}
