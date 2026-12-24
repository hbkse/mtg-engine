use crate::helpers::*;
use crate::ids::CASCADE_BLUFFS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Cascade Bluffs: {T}: Add {C}.
// {U/R}, {T}: Add {U}{U}, {U}{R}, or {R}{R}.
pub fn card() -> CardDefinition {
    filter_land(
        CASCADE_BLUFFS,
        "Cascade Bluffs",
        "{U/R}",
        [ManaType::Blue, ManaType::Red],
    )
}
