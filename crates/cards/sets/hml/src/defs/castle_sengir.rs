use crate::helpers::ice_age::homelands_land;
use crate::ids::CASTLE_SENGIR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Castle Sengir: {T}: Add {C}.
// {1}, {T}: Add {B}.
// {2}, {T}: Add {U} or {R}.
pub fn card() -> CardDefinition {
    homelands_land(
        CASTLE_SENGIR,
        "Castle Sengir",
        ManaType::Black,
        [ManaType::Blue, ManaType::Red],
    )
}
