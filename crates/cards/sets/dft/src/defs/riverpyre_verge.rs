use crate::helpers::*;
use crate::ids::RIVERPYRE_VERGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Blue, Red};

// Riverpyre Verge: {T}: Add {R}.
// {T}: Add {U}. Activate only if you control an Island or a Mountain.
pub fn card() -> CardDefinition {
    verge(
        RIVERPYRE_VERGE,
        "Riverpyre Verge",
        Red,
        Blue,
        ["Island", "Mountain"],
    )
}
