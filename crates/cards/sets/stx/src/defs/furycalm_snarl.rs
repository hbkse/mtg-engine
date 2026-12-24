use crate::helpers::*;
use crate::ids::FURYCALM_SNARL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Furycalm Snarl: As this land enters, you may reveal a Mountain or Plains card from your hand. If you don't, this land enters tapped.
// {T}: Add {R} or {W}.
pub fn card() -> CardDefinition {
    snarl(
        FURYCALM_SNARL,
        "Furycalm Snarl",
        ["Mountain", "Plains"],
        [ManaType::Red, ManaType::White],
    )
}
