use crate::helpers::*;
use crate::ids::DARIGAAZS_CALDERA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Darigaaz's Caldera: When this land enters, sacrifice it unless you return a non-Lair land you control to its owner's hand.
// {T}: Add {B}, {R}, or {G}.
pub fn card() -> CardDefinition {
    lair(
        DARIGAAZS_CALDERA,
        "Darigaaz's Caldera",
        [ManaType::Black, ManaType::Red, ManaType::Green],
    )
}
