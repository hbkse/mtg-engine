use crate::helpers::*;
use crate::ids::FLOODED_GROVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Flooded Grove: {T}: Add {C}.
// {G/U}, {T}: Add {G}{G}, {G}{U}, or {U}{U}.
pub fn card() -> CardDefinition {
    filter_land(
        FLOODED_GROVE,
        "Flooded Grove",
        "{G/U}",
        [ManaType::Green, ManaType::Blue],
    )
}
