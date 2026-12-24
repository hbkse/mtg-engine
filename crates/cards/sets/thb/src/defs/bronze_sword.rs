use crate::ids::BRONZE_SWORD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Bronze Sword: Equipped creature gets +2/+0.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BRONZE_SWORD, "Bronze Sword", "{1}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
}
