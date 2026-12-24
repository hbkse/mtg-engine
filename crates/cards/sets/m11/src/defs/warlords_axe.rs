use crate::ids::WARLORDS_AXE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Warlord's Axe: Equipped creature gets +3/+1.
// Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(WARLORDS_AXE, "Warlord's Axe", "{3}", "{4}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 1))
}
