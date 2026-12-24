use crate::helpers::*;
use crate::ids::VULSHOK_SPLITTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Vulshok Splitter: For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel creature token, then attach this to it.)
// Equipped creature gets +2/+0.
// Equip {2}{R} ({2}{R}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(VULSHOK_SPLITTER, "Vulshok Splitter", "{3}{R}", "{2}{R}")
        .with_ability(for_mirrodin())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
}
