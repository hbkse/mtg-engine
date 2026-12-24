use crate::helpers::*;
use crate::ids::GRAYPELT_REFUGE;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Graypelt Refuge: This land enters tapped.
// When this land enters, you gain 1 life.
// {T}: Add {G} or {W}.
pub fn card() -> CardDefinition {
    gain_land(
        GRAYPELT_REFUGE,
        "Graypelt Refuge",
        [ManaType::Green, ManaType::White],
    )
}
