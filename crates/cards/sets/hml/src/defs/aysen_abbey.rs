use crate::helpers::ice_age::homelands_land;
use crate::ids::AYSEN_ABBEY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Aysen Abbey: {T}: Add {C}.
// {1}, {T}: Add {W}.
// {2}, {T}: Add {G} or {U}.
pub fn card() -> CardDefinition {
    homelands_land(
        AYSEN_ABBEY,
        "Aysen Abbey",
        ManaType::White,
        [ManaType::Green, ManaType::Blue],
    )
}
