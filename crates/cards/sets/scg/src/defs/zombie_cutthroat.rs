use crate::ids::ZOMBIE_CUTTHROAT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Zombie Cutthroat: Morph—Pay 5 life. (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZOMBIE_CUTTHROAT,
        "Zombie Cutthroat",
        "{3}{B}{B}",
        &["Zombie"],
        3,
        4,
    )
    .with_ability(Ability::morph_with(vec![Cost::PayLife(5)]))
}
