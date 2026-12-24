use crate::helpers::*;
use crate::ids::ROCKY_ROADS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::Red;

// Rocky Roads: This land enters tapped unless you control a Mount or Vehicle.
// {T}: Add {R}.
// {1}{R}, {T}, Sacrifice this land: Create a 1/1 colorless Pilot creature token with "This token saddles Mounts and crews Vehicles as though its power were 2 greater." Activate only as a sorcery.
pub fn card() -> CardDefinition {
    roads(ROCKY_ROADS, "Rocky Roads", Red, "{1}{R}")
}
