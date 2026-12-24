use crate::helpers::*;
use crate::ids::STAFF_OF_THE_WILD_MAGUS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Staff of the Wild Magus: Whenever you cast a green spell or a Forest you control enters, you gain 1 life.
pub fn card() -> CardDefinition {
    life_staff(
        STAFF_OF_THE_WILD_MAGUS,
        "Staff of the Wild Magus",
        Color::Green,
        "Forest",
        "Whenever you cast a green spell or a Forest you control enters, you gain 1 life.",
    )
}
