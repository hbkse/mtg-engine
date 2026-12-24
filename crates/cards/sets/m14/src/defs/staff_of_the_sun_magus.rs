use crate::helpers::*;
use crate::ids::STAFF_OF_THE_SUN_MAGUS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Staff of the Sun Magus: Whenever you cast a white spell or a Plains you control enters, you gain 1 life.
pub fn card() -> CardDefinition {
    life_staff(
        STAFF_OF_THE_SUN_MAGUS,
        "Staff of the Sun Magus",
        Color::White,
        "Plains",
        "Whenever you cast a white spell or a Plains you control enters, you gain 1 life.",
    )
}
