use crate::helpers::*;
use crate::ids::REEF_ROADS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::Blue;

// Reef Roads: This land enters tapped unless you control a Mount or Vehicle.
// {T}: Add {U}.
// {1}{U}, {T}, Sacrifice this land: Create a 1/1 colorless Pilot creature token with "This token saddles Mounts and crews Vehicles as though its power were 2 greater." Activate only as a sorcery.
pub fn card() -> CardDefinition {
    roads(REEF_ROADS, "Reef Roads", Blue, "{1}{U}")
}
