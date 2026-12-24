use crate::helpers::*;
use crate::ids::TRAINING_CENTER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Training Center: This land enters tapped unless you have two or more opponents.
// {T}: Add {U} or {R}.
pub fn card() -> CardDefinition {
    two_opponents_land(TRAINING_CENTER, "Training Center", [Blue, Red])
}
