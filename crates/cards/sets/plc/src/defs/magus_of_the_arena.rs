use crate::helpers::*;
use crate::ids::MAGUS_OF_THE_ARENA;
use mtg_engine_core::card::CardDefinition;

// Magus of the Arena: {3}, {T}: Tap target creature you control and target creature of an opponent's choice they control. Those creatures fight each other. (Each deals damage equal to its power to the other.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGUS_OF_THE_ARENA,
        "Magus of the Arena",
        "{4}{R}{R}",
        &["Human", "Wizard"],
        5,
        5,
    )
    .with_ability(arena_fight())
}
