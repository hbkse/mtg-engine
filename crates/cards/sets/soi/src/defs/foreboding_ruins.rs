use crate::helpers::*;
use crate::ids::FOREBODING_RUINS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Foreboding Ruins: As this land enters, you may reveal a Swamp or Mountain card from your hand. If you don't, this land enters tapped.
// {T}: Add {B} or {R}.
pub fn card() -> CardDefinition {
    snarl(
        FOREBODING_RUINS,
        "Foreboding Ruins",
        ["Swamp", "Mountain"],
        [ManaType::Black, ManaType::Red],
    )
}
