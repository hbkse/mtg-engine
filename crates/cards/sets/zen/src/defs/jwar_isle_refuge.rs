use crate::helpers::*;
use crate::ids::JWAR_ISLE_REFUGE;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Jwar Isle Refuge: This land enters tapped.
// When this land enters, you gain 1 life.
// {T}: Add {B} or {B}.
pub fn card() -> CardDefinition {
    gain_land(
        JWAR_ISLE_REFUGE,
        "Jwar Isle Refuge",
        [ManaType::Blue, ManaType::Black],
    )
}
