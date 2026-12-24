use crate::helpers::*;
use crate::ids::SPIREBLUFF_CANAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Spirebluff Canal: This land enters tapped unless you control two or fewer other lands.
// {T}: Add {U} or {R}.
pub fn card() -> CardDefinition {
    fastland(SPIREBLUFF_CANAL, "Spirebluff Canal", [Blue, Red])
}
