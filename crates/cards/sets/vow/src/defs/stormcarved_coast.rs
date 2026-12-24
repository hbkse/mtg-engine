use crate::helpers::*;
use crate::ids::STORMCARVED_COAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Stormcarved Coast: This land enters tapped unless you control two or more other lands.
// {T}: Add {U} or {R}.
pub fn card() -> CardDefinition {
    slow_land(STORMCARVED_COAST, "Stormcarved Coast", [Blue, Red])
}
