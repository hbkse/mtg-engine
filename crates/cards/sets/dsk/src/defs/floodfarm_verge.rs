use crate::helpers::*;
use crate::ids::FLOODFARM_VERGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Blue, White};

// Floodfarm Verge: {T}: Add {W}.
// {T}: Add {U}. Activate only if you control a Plains or an Island.
pub fn card() -> CardDefinition {
    verge(
        FLOODFARM_VERGE,
        "Floodfarm Verge",
        White,
        Blue,
        ["Plains", "Island"],
    )
}
