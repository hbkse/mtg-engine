use crate::helpers::ice_age::homelands_land;
use crate::ids::AN_HAVVA_TOWNSHIP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// An-Havva Township: {T}: Add {C}.
// {1}, {T}: Add {G}.
// {2}, {T}: Add {R} or {W}.
pub fn card() -> CardDefinition {
    homelands_land(
        AN_HAVVA_TOWNSHIP,
        "An-Havva Township",
        ManaType::Green,
        [ManaType::Red, ManaType::White],
    )
}
