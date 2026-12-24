use crate::ids::VANGUARDS_SHIELD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Vanguard's Shield: Equipped creature gets +0/+3 and can block an additional creature each combat.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(VANGUARDS_SHIELD, "Vanguard's Shield", "{2}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 3))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::block_additional(1),
        }))
}
