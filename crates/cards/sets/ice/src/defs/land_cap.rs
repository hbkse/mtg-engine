use crate::helpers::ice_age::depletion_dual;
use crate::ids::LAND_CAP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Land Cap: This land doesn't untap during your untap step if it has a depletion counter on it.
// At the beginning of your upkeep, remove a depletion counter from this land.
// {T}: Add {W} or {U}. Put a depletion counter on this land.
pub fn card() -> CardDefinition {
    depletion_dual(LAND_CAP, "Land Cap", [ManaType::White, ManaType::Blue])
}
