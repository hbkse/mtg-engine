use crate::ids::COBBLED_WINGS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Cobbled Wings: Equipped creature has flying.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(COBBLED_WINGS, "Cobbled Wings", "{2}", "{1}")
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
}
