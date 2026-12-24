use crate::helpers::*;
use crate::ids::SELESNYA_KEYRUNE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Selesnya Keyrune: {T}: Add {G} or {W}.
// {G}{W}: This artifact becomes a 3/3 green and white Wolf artifact creature until end of turn.
pub fn card() -> CardDefinition {
    keyrune(
        SELESNYA_KEYRUNE,
        "Selesnya Keyrune",
        [Green, White],
        "{G}{W}",
        ("Wolf", 3, 3),
        vec![],
        vec![],
        "{G}{W}: This artifact becomes a 3/3 green and white Wolf artifact creature until end of turn.",
    )
}
