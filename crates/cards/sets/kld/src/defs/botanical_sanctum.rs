use crate::helpers::*;
use crate::ids::BOTANICAL_SANCTUM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Botanical Sanctum: This land enters tapped unless you control two or fewer other lands.
// {T}: Add {G} or {U}.
pub fn card() -> CardDefinition {
    fastland(BOTANICAL_SANCTUM, "Botanical Sanctum", [Green, Blue])
}
