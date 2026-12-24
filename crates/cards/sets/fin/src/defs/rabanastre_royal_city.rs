use crate::helpers::*;
use crate::ids::RABANASTRE_ROYAL_CITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Red, White};

// Rabanastre, Royal City: This land enters tapped.
// {T}: Add {R} or {W}.
pub fn card() -> CardDefinition {
    town(
        RABANASTRE_ROYAL_CITY,
        "Rabanastre, Royal City",
        [Red, White],
    )
}
