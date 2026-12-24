use crate::ids::SHORT_SWORD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Short Sword: Equipped creature gets +1/+1.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SHORT_SWORD, "Short Sword", "{1}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
}
