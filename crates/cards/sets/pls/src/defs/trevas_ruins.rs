use crate::helpers::*;
use crate::ids::TREVAS_RUINS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Treva's Ruins: When this land enters, sacrifice it unless you return a non-Lair land you control to its owner's hand.
// {T}: Add {G}, {W}, or {U}.
pub fn card() -> CardDefinition {
    lair(
        TREVAS_RUINS,
        "Treva's Ruins",
        [ManaType::Green, ManaType::White, ManaType::Blue],
    )
}
