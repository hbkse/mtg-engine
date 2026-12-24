use crate::helpers::*;
use crate::ids::BLACKCLEAVE_CLIFFS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Blackcleave Cliffs: This land enters tapped unless you control two or fewer other lands.
// {T}: Add {B} or {R}.
pub fn card() -> CardDefinition {
    fastland(BLACKCLEAVE_CLIFFS, "Blackcleave Cliffs", [Black, Red])
}
