use crate::helpers::*;
use crate::ids::DROMARS_CAVERN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Dromar's Cavern: When this land enters, sacrifice it unless you return a non-Lair land you control to its owner's hand.
// {T}: Add {W}, {U}, or {B}.
pub fn card() -> CardDefinition {
    lair(
        DROMARS_CAVERN,
        "Dromar's Cavern",
        [ManaType::White, ManaType::Blue, ManaType::Black],
    )
}
