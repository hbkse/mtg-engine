use crate::helpers::*;
use crate::ids::ARENA;
use mtg_engine_core::card::CardDefinition;

// Arena: {3}, {T}: Tap target creature you control and target creature of an opponent's choice they control. Those creatures fight each other. (Each deals damage equal to its power to the other.)
pub fn card() -> CardDefinition {
    CardDefinition::land(ARENA, "Arena").with_ability(arena_fight())
}
