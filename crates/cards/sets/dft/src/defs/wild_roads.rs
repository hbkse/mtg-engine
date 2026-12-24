use crate::helpers::*;
use crate::ids::WILD_ROADS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::Green;

// Wild Roads: This land enters tapped unless you control a Mount or Vehicle.
// {T}: Add {G}.
// {1}{G}, {T}, Sacrifice this land: Create a 1/1 colorless Pilot creature token with "This token saddles Mounts and crews Vehicles as though its power were 2 greater." Activate only as a sorcery.
pub fn card() -> CardDefinition {
    roads(WILD_ROADS, "Wild Roads", Green, "{1}{G}")
}
