use crate::helpers::*;
use crate::ids::AKOUM_REFUGE;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Akoum Refuge: This land enters tapped.
// When this land enters, you gain 1 life.
// {T}: Add {B} or {R}.
pub fn card() -> CardDefinition {
    gain_land(
        AKOUM_REFUGE,
        "Akoum Refuge",
        [ManaType::Black, ManaType::Red],
    )
}
