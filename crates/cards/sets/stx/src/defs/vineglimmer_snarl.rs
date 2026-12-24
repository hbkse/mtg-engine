use crate::helpers::*;
use crate::ids::VINEGLIMMER_SNARL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Vineglimmer Snarl: As this land enters, you may reveal a Forest or Island card from your hand. If you don't, this land enters tapped.
// {T}: Add {G} or {U}.
pub fn card() -> CardDefinition {
    snarl(
        VINEGLIMMER_SNARL,
        "Vineglimmer Snarl",
        ["Forest", "Island"],
        [ManaType::Green, ManaType::Blue],
    )
}
