use crate::ids::BONE_SAW;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Bone Saw: Equipped creature gets +1/+0.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BONE_SAW, "Bone Saw", "{0}", "{1}").with_ability(Ability::anthem(
        ObjectFilter::attached(),
        1,
        0,
    ))
}
