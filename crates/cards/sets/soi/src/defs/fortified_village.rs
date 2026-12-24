use crate::helpers::*;
use crate::ids::FORTIFIED_VILLAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Fortified Village: As this land enters, you may reveal a Forest or Plains card from your hand. If you don't, this land enters tapped.
// {T}: Add {G} or {W}.
pub fn card() -> CardDefinition {
    snarl(
        FORTIFIED_VILLAGE,
        "Fortified Village",
        ["Forest", "Plains"],
        [ManaType::Green, ManaType::White],
    )
}
