use crate::helpers::*;
use crate::ids::PRISMARI_CAMPUS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Prismari Campus: This land enters tapped.
// {T}: Add {U} or {R}.
// {4}, {T}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    campus(
        PRISMARI_CAMPUS,
        "Prismari Campus",
        [ManaType::Blue, ManaType::Red],
    )
}
