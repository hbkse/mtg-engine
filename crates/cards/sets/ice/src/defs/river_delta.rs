use crate::helpers::ice_age::depletion_dual;
use crate::ids::RIVER_DELTA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// River Delta: This land doesn't untap during your untap step if it has a depletion counter on it.
// At the beginning of your upkeep, remove a depletion counter from this land.
// {T}: Add {U} or {B}. Put a depletion counter on this land.
pub fn card() -> CardDefinition {
    depletion_dual(
        RIVER_DELTA,
        "River Delta",
        [ManaType::Blue, ManaType::Black],
    )
}
