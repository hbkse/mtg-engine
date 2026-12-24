use crate::helpers::*;
use crate::ids::TRAINING_COMPOUND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Training Compound: {T}: Add {C}. {T}: Add {R} or {G}. Activate only if this land entered this turn or if you control a basic land.
pub fn card() -> CardDefinition {
    entered_or_basic_land(TRAINING_COMPOUND, "Training Compound", [Red, Green])
}
