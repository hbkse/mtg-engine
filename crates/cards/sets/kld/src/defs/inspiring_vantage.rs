use crate::helpers::*;
use crate::ids::INSPIRING_VANTAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Inspiring Vantage: This land enters tapped unless you control two or fewer other lands.
// {T}: Add {R} or {W}.
pub fn card() -> CardDefinition {
    fastland(INSPIRING_VANTAGE, "Inspiring Vantage", [Red, White])
}
