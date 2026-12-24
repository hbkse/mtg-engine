use crate::helpers::*;
use crate::ids::FROSTBOIL_SNARL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Frostboil Snarl: As this land enters, you may reveal an Island or Mountain card from your hand. If you don't, this land enters tapped.
// {T}: Add {U} or {R}.
pub fn card() -> CardDefinition {
    snarl(
        FROSTBOIL_SNARL,
        "Frostboil Snarl",
        ["Island", "Mountain"],
        [ManaType::Blue, ManaType::Red],
    )
}
