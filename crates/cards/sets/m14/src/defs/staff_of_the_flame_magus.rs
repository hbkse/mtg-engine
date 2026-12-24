use crate::helpers::*;
use crate::ids::STAFF_OF_THE_FLAME_MAGUS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Staff of the Flame Magus: Whenever you cast a red spell or a Mountain you control enters, you gain 1 life.
pub fn card() -> CardDefinition {
    life_staff(
        STAFF_OF_THE_FLAME_MAGUS,
        "Staff of the Flame Magus",
        Color::Red,
        "Mountain",
        "Whenever you cast a red spell or a Mountain you control enters, you gain 1 life.",
    )
}
