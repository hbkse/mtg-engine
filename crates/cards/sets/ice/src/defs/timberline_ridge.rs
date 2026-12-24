use crate::helpers::ice_age::depletion_dual;
use crate::ids::TIMBERLINE_RIDGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Timberline Ridge: This land doesn't untap during your untap step if it has a depletion counter on it.
// At the beginning of your upkeep, remove a depletion counter from this land.
// {T}: Add {R} or {G}. Put a depletion counter on this land.
pub fn card() -> CardDefinition {
    depletion_dual(
        TIMBERLINE_RIDGE,
        "Timberline Ridge",
        [ManaType::Red, ManaType::Green],
    )
}
