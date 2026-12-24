use crate::ids::WASTES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Wastes: {T}: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::basic_land(WASTES, "Wastes", ManaType::Colorless)
        // Wastes has no land type (rule 205.3i).
        .with_subtypes(&[])
}
