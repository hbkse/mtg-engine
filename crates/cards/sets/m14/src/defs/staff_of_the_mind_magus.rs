use crate::helpers::*;
use crate::ids::STAFF_OF_THE_MIND_MAGUS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Staff of the Mind Magus: Whenever you cast a blue spell or an Island you control enters, you gain 1 life.
pub fn card() -> CardDefinition {
    life_staff(
        STAFF_OF_THE_MIND_MAGUS,
        "Staff of the Mind Magus",
        Color::Blue,
        "Island",
        "Whenever you cast a blue spell or an Island you control enters, you gain 1 life.",
    )
}
