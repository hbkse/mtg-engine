use crate::ids::CANYON_LURKERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Canyon Lurkers: Morph {3}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CANYON_LURKERS,
        "Canyon Lurkers",
        "{4}{R}",
        &["Human", "Rogue"],
        5,
        2,
    )
    .with_ability(Ability::morph("{3}{R}"))
}
