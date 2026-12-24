use crate::helpers::*;
use crate::ids::SUNDOWN_PASS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Sundown Pass: This land enters tapped unless you control two or more other lands.
// {T}: Add {R} or {W}.
pub fn card() -> CardDefinition {
    slow_land(SUNDOWN_PASS, "Sundown Pass", [Red, White])
}
