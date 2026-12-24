use crate::helpers::*;
use crate::ids::SHINESHADOW_SNARL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Shineshadow Snarl: As this land enters, you may reveal a Plains or Swamp card from your hand. If you don't, this land enters tapped.
// {T}: Add {W} or {B}.
pub fn card() -> CardDefinition {
    snarl(
        SHINESHADOW_SNARL,
        "Shineshadow Snarl",
        ["Plains", "Swamp"],
        [ManaType::White, ManaType::Black],
    )
}
