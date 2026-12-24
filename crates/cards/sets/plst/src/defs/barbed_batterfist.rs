use crate::helpers::*;
use crate::ids::BARBED_BATTERFIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Barbed Batterfist: For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel creature token, then attach this to it.)
// Equipped creature gets +1/-1.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BARBED_BATTERFIST, "Barbed Batterfist", "{1}{R}", "{1}")
        .with_ability(for_mirrodin())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, -1))
}
