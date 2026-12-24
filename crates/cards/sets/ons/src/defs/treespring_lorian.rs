use crate::ids::TREESPRING_LORIAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Treespring Lorian: Morph {5}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TREESPRING_LORIAN,
        "Treespring Lorian",
        "{5}{G}",
        &["Beast"],
        5,
        4,
    )
    .with_ability(Ability::morph("{5}{G}"))
}
