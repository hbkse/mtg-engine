use crate::helpers::*;
use crate::ids::INSOMNIA_CROWN_CITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, White};

// Insomnia, Crown City: This land enters tapped.
// {T}: Add {W} or {B}.
pub fn card() -> CardDefinition {
    town(INSOMNIA_CROWN_CITY, "Insomnia, Crown City", [White, Black])
}
