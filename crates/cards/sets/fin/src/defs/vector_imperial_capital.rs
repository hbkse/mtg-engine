use crate::helpers::*;
use crate::ids::VECTOR_IMPERIAL_CAPITAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, Red};

// Vector, Imperial Capital: This land enters tapped.
// {T}: Add {B} or {R}.
pub fn card() -> CardDefinition {
    town(
        VECTOR_IMPERIAL_CAPITAL,
        "Vector, Imperial Capital",
        [Black, Red],
    )
}
