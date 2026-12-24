use crate::helpers::*;
use crate::ids::GAME_TRAIL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Game Trail: As this land enters, you may reveal a Mountain or Forest card from your hand. If you don't, this land enters tapped.
// {T}: Add {R} or {G}.
pub fn card() -> CardDefinition {
    snarl(
        GAME_TRAIL,
        "Game Trail",
        ["Mountain", "Forest"],
        [ManaType::Red, ManaType::Green],
    )
}
