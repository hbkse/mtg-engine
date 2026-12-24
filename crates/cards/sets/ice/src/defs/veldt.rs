use crate::helpers::ice_age::depletion_dual;
use crate::ids::VELDT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Veldt: This land doesn't untap during your untap step if it has a depletion counter on it.
// At the beginning of your upkeep, remove a depletion counter from this land.
// {T}: Add {G} or {W}. Put a depletion counter on this land.
pub fn card() -> CardDefinition {
    depletion_dual(VELDT, "Veldt", [ManaType::Green, ManaType::White])
}
