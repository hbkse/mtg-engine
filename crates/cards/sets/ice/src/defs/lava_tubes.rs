use crate::helpers::ice_age::depletion_dual;
use crate::ids::LAVA_TUBES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Lava Tubes: This land doesn't untap during your untap step if it has a depletion counter on it.
// At the beginning of your upkeep, remove a depletion counter from this land.
// {T}: Add {B} or {R}. Put a depletion counter on this land.
pub fn card() -> CardDefinition {
    depletion_dual(LAVA_TUBES, "Lava Tubes", [ManaType::Black, ManaType::Red])
}
