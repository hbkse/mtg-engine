use crate::helpers::*;
use crate::ids::SPECTACLE_SUMMIT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Spectacle Summit: This land enters tapped.
// {T}: Add {U} or {R}.
// {2}{U}{R}, {T}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    surveil_land(
        SPECTACLE_SUMMIT,
        "Spectacle Summit",
        [Blue, Red],
        "{2}{U}{R}",
    )
}
