use crate::ids::SHUKO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Shuko: Equipped creature gets +1/+0.
// Equip {0} ({0}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SHUKO, "Shuko", "{1}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{0}"))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
}
