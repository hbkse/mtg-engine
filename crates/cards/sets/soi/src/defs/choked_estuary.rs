use crate::helpers::*;
use crate::ids::CHOKED_ESTUARY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Choked Estuary: As this land enters, you may reveal an Island or Swamp card from your hand. If you don't, this land enters tapped.
// {T}: Add {U} or {B}.
pub fn card() -> CardDefinition {
    snarl(
        CHOKED_ESTUARY,
        "Choked Estuary",
        ["Island", "Swamp"],
        [ManaType::Blue, ManaType::Black],
    )
}
