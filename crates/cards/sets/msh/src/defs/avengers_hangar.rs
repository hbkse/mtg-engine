use crate::helpers::*;
use crate::ids::AVENGERS_HANGAR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Avengers Hangar: This land enters tapped. When this land enters, you gain 1 life. {T}: Add {W} or {U}.
pub fn card() -> CardDefinition {
    gain_land(AVENGERS_HANGAR, "Avengers Hangar", [White, Blue])
}
