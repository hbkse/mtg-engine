use crate::helpers::*;
use crate::ids::TRANSFORMATIVE_COMMONS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Transformative Commons: This land enters tapped unless you control a planeswalker. {T}: Add {G} or {U}.
pub fn card() -> CardDefinition {
    planeswalker_land(
        TRANSFORMATIVE_COMMONS,
        "Transformative Commons",
        [Green, Blue],
    )
}
