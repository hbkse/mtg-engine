use crate::ids::TITANIC_BULVOX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Titanic Bulvox: Trample
// Morph {4}{G}{G}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TITANIC_BULVOX,
        "Titanic Bulvox",
        "{6}{G}{G}",
        &["Beast"],
        7,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::morph("{4}{G}{G}{G}"))
}
