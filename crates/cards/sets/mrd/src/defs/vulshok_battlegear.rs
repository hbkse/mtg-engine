use crate::ids::VULSHOK_BATTLEGEAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Vulshok Battlegear: Equipped creature gets +3/+3.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VULSHOK_BATTLEGEAR, "Vulshok Battlegear", "{3}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{3}"))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
}
