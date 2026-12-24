use crate::helpers::*;
use crate::ids::AMORPHOUS_AXE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Amorphous Axe: Equipped creature gets +3/+0 and is every creature type.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(AMORPHOUS_AXE, "Amorphous Axe", "{2}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 0))
        .with_ability(becomes(mtg_engine_core::effect::CharacteristicChanges {
            all_creature_types: true,
            ..Default::default()
        }))
}
