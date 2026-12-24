use crate::helpers::*;
use crate::ids::BARON_AIRSHIP_KINGDOM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Blue, Red};

// Baron, Airship Kingdom: This land enters tapped.
// {T}: Add {U} or {R}.
pub fn card() -> CardDefinition {
    town(BARON_AIRSHIP_KINGDOM, "Baron, Airship Kingdom", [Blue, Red])
}
