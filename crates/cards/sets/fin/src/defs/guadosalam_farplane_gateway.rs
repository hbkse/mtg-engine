use crate::helpers::*;
use crate::ids::GUADOSALAM_FARPLANE_GATEWAY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Blue, Green};

// Guadosalam, Farplane Gateway: This land enters tapped.
// {T}: Add {G} or {U}.
pub fn card() -> CardDefinition {
    town(
        GUADOSALAM_FARPLANE_GATEWAY,
        "Guadosalam, Farplane Gateway",
        [Green, Blue],
    )
}
