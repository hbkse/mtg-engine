use crate::ids::CULTISTS_STAFF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Cultist's Staff: Equipped creature gets +2/+2.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(CULTISTS_STAFF, "Cultist's Staff", "{2}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
}
