use crate::helpers::*;
use crate::ids::NECROBLOSSOM_SNARL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Necroblossom Snarl: As this land enters, you may reveal a Swamp or Forest card from your hand. If you don't, this land enters tapped.
// {T}: Add {B} or {G}.
pub fn card() -> CardDefinition {
    snarl(
        NECROBLOSSOM_SNARL,
        "Necroblossom Snarl",
        ["Swamp", "Forest"],
        [ManaType::Black, ManaType::Green],
    )
}
