use crate::helpers::*;
use crate::ids::SPECTATOR_SEATING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Spectator Seating: This land enters tapped unless you have two or more opponents.
// {T}: Add {R} or {W}.
pub fn card() -> CardDefinition {
    two_opponents_land(SPECTATOR_SEATING, "Spectator Seating", [Red, White])
}
