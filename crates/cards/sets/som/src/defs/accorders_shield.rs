use crate::ids::ACCORDERS_SHIELD;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Accorder's Shield: Equipped creature gets +0/+3 and has vigilance. (Attacking doesn't cause it to tap.)
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(ACCORDERS_SHIELD, "Accorder's Shield", "{0}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 3))
        .with_ability(Ability::grant(ObjectFilter::attached(), Vigilance))
}
