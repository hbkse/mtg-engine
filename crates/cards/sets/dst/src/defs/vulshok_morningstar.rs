use crate::ids::VULSHOK_MORNINGSTAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Vulshok Morningstar: Equipped creature gets +2/+2.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(VULSHOK_MORNINGSTAR, "Vulshok Morningstar", "{2}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
}
