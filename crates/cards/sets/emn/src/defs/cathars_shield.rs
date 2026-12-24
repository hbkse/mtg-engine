use crate::ids::CATHARS_SHIELD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Cathar's Shield: Equipped creature gets +0/+3 and has vigilance.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(CATHARS_SHIELD, "Cathar's Shield", "{0}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 3))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
}
