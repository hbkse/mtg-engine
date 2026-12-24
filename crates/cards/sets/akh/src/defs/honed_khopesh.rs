use crate::ids::HONED_KHOPESH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Honed Khopesh: Equipped creature gets +1/+1.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(HONED_KHOPESH, "Honed Khopesh", "{1}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
}
