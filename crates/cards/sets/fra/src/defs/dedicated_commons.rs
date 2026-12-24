use crate::helpers::*;
use crate::ids::DEDICATED_COMMONS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Dedicated Commons: This land enters tapped unless you control a planeswalker. {T}: Add {R} or {W}.
pub fn card() -> CardDefinition {
    planeswalker_land(DEDICATED_COMMONS, "Dedicated Commons", [Red, White])
}
