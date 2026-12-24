use crate::helpers::*;
use crate::ids::KAZANDU_REFUGE;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Kazandu Refuge: This land enters tapped.
// When this land enters, you gain 1 life.
// {T}: Add {R} or {G}.
pub fn card() -> CardDefinition {
    gain_land(
        KAZANDU_REFUGE,
        "Kazandu Refuge",
        [ManaType::Red, ManaType::Green],
    )
}
