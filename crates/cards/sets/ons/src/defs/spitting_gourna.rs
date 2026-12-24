use crate::ids::SPITTING_GOURNA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Spitting Gourna: Reach (This creature can block creatures with flying.)
// Morph {4}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPITTING_GOURNA,
        "Spitting Gourna",
        "{3}{G}{G}",
        &["Beast"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::morph("{4}{G}"))
}
