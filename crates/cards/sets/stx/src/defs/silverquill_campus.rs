use crate::helpers::*;
use crate::ids::SILVERQUILL_CAMPUS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Silverquill Campus: This land enters tapped.
// {T}: Add {W} or {B}.
// {4}, {T}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    campus(
        SILVERQUILL_CAMPUS,
        "Silverquill Campus",
        [ManaType::White, ManaType::Black],
    )
}
