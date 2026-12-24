use crate::helpers::*;
use crate::ids::BROKERS_HIDEOUT;
use mtg_engine_core::card::CardDefinition;

// Brokers Hideout: When this land enters, sacrifice it. When you do, search your library for a basic Forest, Plains, or Island card, put it onto the battlefield tapped, then shuffle and you gain 1 life.
pub fn card() -> CardDefinition {
    sac_fetch_land(
        BROKERS_HIDEOUT,
        "Brokers Hideout",
        ["Forest", "Plains", "Island"],
    )
}
