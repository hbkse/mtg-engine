use crate::ids::SLAGWURM_ARMOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Slagwurm Armor: Equipped creature gets +0/+6.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SLAGWURM_ARMOR, "Slagwurm Armor", "{1}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{3}"))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 6))
}
