use crate::ids::_2_MACE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// +2 Mace: Equipped creature gets +2/+2.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(_2_MACE, "+2 Mace", "{1}{W}", "{3}").with_ability(Ability::anthem(
        ObjectFilter::attached(),
        2,
        2,
    ))
}
