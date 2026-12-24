use crate::ids::SAGU_ARCHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Sagu Archer: Reach (This creature can block creatures with flying.)
// Morph {4}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAGU_ARCHER,
        "Sagu Archer",
        "{4}{G}",
        &["Snake", "Archer"],
        2,
        5,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::morph("{4}{G}"))
}
