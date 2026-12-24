use crate::ids::DARKSTEEL_AXE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Darksteel Axe: Indestructible (Effects that say "destroy" don't destroy this Equipment.)
// Equipped creature gets +2/+0.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DARKSTEEL_AXE, "Darksteel Axe", "{1}")
        .with_subtypes(&["Equipment"])
        .with_keywords(&[Keyword::Indestructible])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(Ability::equip("{2}"))
}
