use crate::helpers::ice_age::homelands_land;
use crate::ids::KOSKUN_KEEP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Koskun Keep: {T}: Add {C}.
// {1}, {T}: Add {R}.
// {2}, {T}: Add {B} or {G}.
pub fn card() -> CardDefinition {
    homelands_land(
        KOSKUN_KEEP,
        "Koskun Keep",
        ManaType::Red,
        [ManaType::Black, ManaType::Green],
    )
}
