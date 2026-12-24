use crate::ids::BONESPLITTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Bonesplitter: Equipped creature gets +2/+0.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BONESPLITTER, "Bonesplitter", "{1}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{1}"))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
}
