use crate::ids::TOWERING_BALOTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Towering Baloth: Morph {6}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOWERING_BALOTH,
        "Towering Baloth",
        "{6}{G}{G}",
        &["Beast"],
        7,
        6,
    )
    .with_ability(Ability::morph("{6}{G}"))
}
