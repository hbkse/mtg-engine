use crate::ids::KROSAN_COLOSSUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Krosan Colossus: Morph {6}{G}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KROSAN_COLOSSUS,
        "Krosan Colossus",
        "{6}{G}{G}{G}",
        &["Beast"],
        9,
        9,
    )
    .with_ability(Ability::morph("{6}{G}{G}"))
}
