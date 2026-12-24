use crate::ids::TORCH_GAUNTLET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Torch Gauntlet: Equipped creature gets +2/+0.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(TORCH_GAUNTLET, "Torch Gauntlet", "{2}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
}
