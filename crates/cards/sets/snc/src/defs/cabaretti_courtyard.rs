use crate::helpers::*;
use crate::ids::CABARETTI_COURTYARD;
use mtg_engine_core::card::CardDefinition;

// Cabaretti Courtyard: When this land enters, sacrifice it. When you do, search your library for a basic Mountain, Forest, or Plains card, put it onto the battlefield tapped, then shuffle and you gain 1 life.
pub fn card() -> CardDefinition {
    sac_fetch_land(
        CABARETTI_COURTYARD,
        "Cabaretti Courtyard",
        ["Mountain", "Forest", "Plains"],
    )
}
