use crate::helpers::*;
use crate::ids::FIELDS_OF_STRIFE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Fields of Strife: This land enters tapped.
// {T}: Add {R} or {W}.
// {2}{R}{W}, {T}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    surveil_land(
        FIELDS_OF_STRIFE,
        "Fields of Strife",
        [Red, White],
        "{2}{R}{W}",
    )
}
