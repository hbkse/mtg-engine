use crate::helpers::*;
use crate::ids::VIRIDESCENT_BOG;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Viridescent Bog: {1}, {T}: Add {B}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::land(VIRIDESCENT_BOG, "Viridescent Bog")
        .with_ability(one_and_tap_for(ManaType::Black, ManaType::Green))
}
