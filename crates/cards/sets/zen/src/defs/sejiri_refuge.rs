use crate::helpers::*;
use crate::ids::SEJIRI_REFUGE;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Sejiri Refuge: This land enters tapped.
// When this land enters, you gain 1 life.
// {T}: Add {W} or {B}.
pub fn card() -> CardDefinition {
    gain_land(
        SEJIRI_REFUGE,
        "Sejiri Refuge",
        [ManaType::White, ManaType::Blue],
    )
}
