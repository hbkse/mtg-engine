use crate::helpers::*;
use crate::ids::LOREHOLD_CAMPUS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Lorehold Campus: This land enters tapped.
// {T}: Add {R} or {W}.
// {4}, {T}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    campus(
        LOREHOLD_CAMPUS,
        "Lorehold Campus",
        [ManaType::Red, ManaType::White],
    )
}
