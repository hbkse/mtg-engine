use crate::ids::HARDENED_SCALE_ARMOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Hardened-Scale Armor: Enchant creature
// Enchanted creature gets +3/+3.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        HARDENED_SCALE_ARMOR,
        "Hardened-Scale Armor",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
}
