use crate::helpers::*;
use crate::ids::RITHS_GROVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Rith's Grove: When this land enters, sacrifice it unless you return a non-Lair land you control to its owner's hand.
// {T}: Add {R}, {G}, or {W}.
pub fn card() -> CardDefinition {
    lair(
        RITHS_GROVE,
        "Rith's Grove",
        [ManaType::Red, ManaType::Green, ManaType::White],
    )
}
