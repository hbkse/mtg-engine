use crate::helpers::*;
use crate::ids::FATEHOLD_ANNEX;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Fatehold Annex: This land enters tapped unless you control a planeswalker. {T}: Add {W} or {U}.
pub fn card() -> CardDefinition {
    planeswalker_land(FATEHOLD_ANNEX, "Fatehold Annex", [White, Blue])
}
