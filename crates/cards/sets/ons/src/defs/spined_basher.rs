use crate::ids::SPINED_BASHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Spined Basher: Morph {2}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPINED_BASHER,
        "Spined Basher",
        "{2}{B}",
        &["Zombie", "Beast"],
        3,
        1,
    )
    .with_ability(Ability::morph("{2}{B}"))
}
