use crate::ids::VETERANS_SIDEARM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Veteran's Sidearm: Equipped creature gets +1/+1.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(VETERANS_SIDEARM, "Veteran's Sidearm", "{2}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
}
