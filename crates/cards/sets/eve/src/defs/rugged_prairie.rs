use crate::helpers::*;
use crate::ids::RUGGED_PRAIRIE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Rugged Prairie: {T}: Add {C}.
// {R/W}, {T}: Add {R}{R}, {R}{W}, or {W}{W}.
pub fn card() -> CardDefinition {
    filter_land(
        RUGGED_PRAIRIE,
        "Rugged Prairie",
        "{R/W}",
        [ManaType::Red, ManaType::White],
    )
}
