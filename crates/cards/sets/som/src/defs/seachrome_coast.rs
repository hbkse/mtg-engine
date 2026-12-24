use crate::helpers::*;
use crate::ids::SEACHROME_COAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Seachrome Coast: This land enters tapped unless you control two or fewer other lands.
// {T}: Add {W} or {U}.
pub fn card() -> CardDefinition {
    fastland(SEACHROME_COAST, "Seachrome Coast", [White, Blue])
}
