use crate::helpers::*;
use crate::ids::BOROS_GARRISON;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Boros Garrison: This land enters tapped.
// When this land enters, return a land you control to its owner's hand.
// {T}: Add {R}{W}.
pub fn card() -> CardDefinition {
    karoo(BOROS_GARRISON, "Boros Garrison", [Red, White])
}
