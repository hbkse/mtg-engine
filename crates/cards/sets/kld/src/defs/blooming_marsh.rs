use crate::helpers::*;
use crate::ids::BLOOMING_MARSH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Blooming Marsh: This land enters tapped unless you control two or fewer other lands.
// {T}: Add {B} or {G}.
pub fn card() -> CardDefinition {
    fastland(BLOOMING_MARSH, "Blooming Marsh", [Black, Green])
}
