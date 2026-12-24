use crate::helpers::*;
use crate::ids::CROSISS_CATACOMBS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Crosis's Catacombs: When this land enters, sacrifice it unless you return a non-Lair land you control to its owner's hand.
// {T}: Add {U}, {B}, or {R}.
pub fn card() -> CardDefinition {
    lair(
        CROSISS_CATACOMBS,
        "Crosis's Catacombs",
        [ManaType::Blue, ManaType::Black, ManaType::Red],
    )
}
