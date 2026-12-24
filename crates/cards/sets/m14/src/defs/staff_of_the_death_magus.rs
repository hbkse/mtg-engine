use crate::helpers::*;
use crate::ids::STAFF_OF_THE_DEATH_MAGUS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Staff of the Death Magus: Whenever you cast a black spell or a Swamp you control enters, you gain 1 life.
pub fn card() -> CardDefinition {
    life_staff(
        STAFF_OF_THE_DEATH_MAGUS,
        "Staff of the Death Magus",
        Color::Black,
        "Swamp",
        "Whenever you cast a black spell or a Swamp you control enters, you gain 1 life.",
    )
}
