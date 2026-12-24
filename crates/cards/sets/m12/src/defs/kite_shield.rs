use crate::ids::KITE_SHIELD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Kite Shield: Equipped creature gets +0/+3.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(KITE_SHIELD, "Kite Shield", "{0}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 3))
}
