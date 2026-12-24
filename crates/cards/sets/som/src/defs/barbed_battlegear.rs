use crate::ids::BARBED_BATTLEGEAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Barbed Battlegear: Equipped creature gets +4/-1.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BARBED_BATTLEGEAR, "Barbed Battlegear", "{3}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 4, -1))
        .with_ability(Ability::equip("{2}"))
}
